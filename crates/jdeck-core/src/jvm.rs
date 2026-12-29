//! Read-only JVM process radar and tightly guarded runtime operations.
//!
//! Every destructive operation re-scans the host and refuses to act unless the
//! target PID still belongs to a `java`/`javaw` executable. No test in this
//! module touches a process it did not create itself.

use crate::{config::ConfigStore, model::platform_path_key, platform, Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    io::{Read, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const MAX_DUMP_BYTES: u64 = 16 * 1024 * 1024;
const DUMP_TIMEOUT: Duration = Duration::from_secs(10);

/// A JVM process as displayed by the radar. Paths are only used locally; the
/// environment snapshot never serializes this type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct JvmProcess {
    pub pid: u32,
    pub display_name: String,
    pub command_line: String,
    pub executable_path: String,
    pub memory_bytes: u64,
    pub ports: Vec<u16>,
    pub started_at: Option<String>,
    pub jdk_id: Option<String>,
    pub jdk_name: Option<String>,
    pub xmx: Option<String>,
    pub xms: Option<String>,
    pub profile: Option<String>,
    pub server_port: Option<String>,
}

impl JvmProcess {
    fn memory_mb(&self) -> u64 {
        self.memory_bytes / (1024 * 1024)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedCommand {
    pub display_name: String,
    pub xmx: Option<String>,
    pub xms: Option<String>,
    pub profile: Option<String>,
    pub server_port: Option<String>,
}

/// Pure command-line parser shared by the Windows and macOS scanners.
///
/// It skips JVM flags and their separate arguments, then uses `-jar <file>` or
/// the first non-flag token as the readable display name.
pub fn parse_command_line(command: &str) -> ParsedCommand {
    let tokens = command_line_tokens(command);
    let mut parsed = ParsedCommand::default();
    // The first token is the java/javaw executable itself, never a main class.
    let mut index = usize::from(
        tokens
            .first()
            .is_some_and(|token| is_java_executable(token)),
    );
    // Options whose value is a separate argument and must not be mistaken for
    // the main class.
    const VALUE_FLAGS: [&str; 11] = [
        "-cp",
        "-classpath",
        "--class-path",
        "--add-opens",
        "--add-exports",
        "--add-modules",
        "--module-path",
        "-p",
        "--module",
        "-m",
        "-javaagent",
    ];
    while index < tokens.len() {
        let token = tokens[index].as_str();
        if VALUE_FLAGS
            .iter()
            .any(|flag| token.eq_ignore_ascii_case(flag))
        {
            index += 2;
            continue;
        }
        if token.starts_with("-javaagent:")
            || VALUE_FLAGS
                .iter()
                .any(|flag| token.starts_with(&format!("{flag}=")))
        {
            index += 1;
            continue;
        }
        if let Some(value) = token.strip_prefix("-Xmx") {
            parsed.xmx = Some(value.to_string());
        } else if let Some(value) = token.strip_prefix("-Xms") {
            parsed.xms = Some(value.to_string());
        } else if let Some(value) = token.strip_prefix("-Dspring.profiles.active=") {
            parsed.profile = Some(value.to_string());
        } else if let Some(value) = token.strip_prefix("-Dserver.port=") {
            parsed.server_port = Some(value.to_string());
        } else if token == "-jar" || token.eq_ignore_ascii_case("--jar") {
            if let Some(jar) = tokens.get(index + 1) {
                parsed.display_name = jar
                    .rsplit(['/', '\\'])
                    .find(|segment| !segment.is_empty())
                    .unwrap_or(jar.as_str())
                    .to_owned();
                index += 2;
                continue;
            }
        } else if !token.starts_with('-') && !token.is_empty() {
            // Keep scanning trailing JVM flags even after the main class:
            // `java com.Main -Xmx2g` is a common launcher form.
            if parsed.display_name.is_empty() {
                parsed.display_name = token.to_string();
            }
        }
        index += 1;
    }
    if parsed.display_name.is_empty() {
        parsed.display_name = "java".into();
    }
    parsed
}

/// Tokenize a command line without depending on a shell. Handles quoted JVM
/// arguments (`-Dspring.profiles.active="dev,test"`) and Windows paths.
fn command_line_tokens(command: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for character in command.trim().chars() {
        match quote {
            Some(q) if character == q => quote = None,
            Some(_) => current.push(character),
            None if character == '"' || character == '\'' => {
                quote = Some(character);
                started = true;
            }
            None if character.is_whitespace() => {
                if started {
                    tokens.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            None => {
                current.push(character);
                started = true;
            }
        }
    }
    if started {
        tokens.push(current);
    }
    tokens
}

/// Parse `netstat -ano -p tcp` list output for one PID.
pub fn parse_netstat_ports(output: &str, pid: u32) -> Vec<u16> {
    let mut result = Vec::new();
    for line in output.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5
            || !fields[0].eq_ignore_ascii_case("tcp")
            || !fields[3].eq_ignore_ascii_case("listening")
        {
            continue;
        }
        if fields[4].parse::<u32>().ok() != Some(pid) {
            continue;
        }
        if let Some(port) = fields[1]
            .rsplit(':')
            .next()
            .and_then(|text| text.parse::<u16>().ok())
        {
            if !result.contains(&port) {
                result.push(port);
            }
        }
    }
    result.sort_unstable();
    result
}

/// Parse `lsof -nP -iTCP -sTCP:LISTEN -F pn` output. `p` starts a new process
/// record, `n` is a `address:port` name. Only ports for `pid` are returned.
pub fn parse_lsof_ports(output: &str, pid: u32) -> Vec<u16> {
    let mut current = None;
    let mut result = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        let (kind, value) = match line.as_bytes().first() {
            Some(b'p') => (Some('p'), &line[1..]),
            Some(b'n') => (None, &line[1..]),
            _ => continue,
        };
        if kind == Some('p') {
            current = value.trim().parse::<u32>().ok();
            continue;
        }
        if current != Some(pid) {
            continue;
        }
        let port = value
            .rsplit_once(':')
            .and_then(|(_, port)| port.trim().parse::<u16>().ok());
        if let Some(port) = port {
            if !result.contains(&port) {
                result.push(port);
            }
        }
    }
    result.sort_unstable();
    result
}

/// Guard used before any process operation. Accepts only a real java/javaw
/// executable name; `cmd`, `powershell` and PID-reused processes are rejected.
pub fn is_java_executable(path: &str) -> bool {
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    name == "java" || name == "java.exe" || name == "javaw" || name == "javaw.exe"
}

fn timestamp() -> Result<String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    Ok(format!(
        "{:014}",
        now.as_secs() * 1_000 + u64::from(now.subsec_millis())
    ))
}

/// Bounded process output capture with timeout. Uses only std + tempfile so the
/// JVM radar stays inside the `manager` feature (no `downloads` dependency).
fn capture_limited(command: &mut Command, timeout: Duration, max_bytes: u64) -> Result<Vec<u8>> {
    let mut output = tempfile::tempfile()?;
    let mut error = tempfile::tempfile()?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(error.try_clone()?)
        .spawn()?;
    let start = Instant::now();
    loop {
        if start.elapsed() > timeout
            || output.metadata()?.len() > max_bytes
            || error.metadata()?.len() > max_bytes
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::Invalid(
                "Native operation exceeded its time or output limit".into(),
            ));
        }
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                let mut text = String::new();
                let _ = error.rewind();
                let _ = error.take(16 * 1024).read_to_string(&mut text);
                return Err(Error::Invalid(format!(
                    "Native operation failed: {}",
                    text.trim()
                )));
            }
            output.rewind()?;
            let mut bytes = Vec::new();
            output.take(max_bytes + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > max_bytes {
                return Err(Error::Invalid("Native output exceeds limit".into()));
            }
            return Ok(bytes);
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[derive(Debug, Clone)]
struct RawProcess {
    pid: u32,
    executable: String,
    command_line: String,
    memory_bytes: u64,
    started_at: Option<String>,
}

#[cfg(target_os = "windows")]
fn raw_processes() -> Result<Vec<RawProcess>> {
    // Read-only CIM query. One compact JSON object per line, no shell expansion.
    const SCRIPT: &str = r#"$ErrorActionPreference='Stop'; Get-CimInstance Win32_Process -Filter "Name='java.exe' OR Name='javaw.exe'" | ForEach-Object { [pscustomobject]@{ pid=$_.ProcessId; exe=[string]$_.ExecutablePath; cmd=[string]$_.CommandLine; mem=[int64]$_.WorkingSetSize; started=[string]$_.CreationDate } | ConvertTo-Json -Compress }"#;
    let mut command = platform::java_command(Path::new("powershell.exe"));
    command.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]);
    let bytes = capture_limited(&mut command, Duration::from_secs(20), 8 * 1024 * 1024)?;
    let text = String::from_utf8(bytes).map_err(|error| Error::Invalid(error.to_string()))?;
    let mut result = Vec::new();
    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let value: serde_json::Value =
            serde_json::from_str(line).map_err(|error| Error::Invalid(error.to_string()))?;
        let Some(pid) = value.get("pid").and_then(|value| value.as_u64()) else {
            continue;
        };
        let executable = value
            .get("exe")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string();
        if !is_java_executable(&executable) {
            continue;
        }
        let command_line = value
            .get("cmd")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_string();
        let started_at = value
            .get("started")
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned);
        result.push(RawProcess {
            pid: pid as u32,
            executable,
            command_line,
            memory_bytes: value
                .get("mem")
                .and_then(|value| value.as_u64())
                .unwrap_or(0),
            started_at,
        });
    }
    Ok(result)
}

#[cfg(target_os = "macos")]
fn raw_processes() -> Result<Vec<RawProcess>> {
    let mut command = platform::java_command(Path::new("ps"));
    command.args(["-axo", "pid=,rss=,args="]);
    let bytes = capture_limited(&mut command, Duration::from_secs(20), 8 * 1024 * 1024)?;
    let text = String::from_utf8(bytes).map_err(|error| Error::Invalid(error.to_string()))?;
    let mut result = Vec::new();
    for line in text.lines() {
        let mut parts = line.trim().splitn(3, char::is_whitespace);
        let (Some(pid), Some(rss), Some(command_line)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let command_line = command_line.trim().to_string();
        let executable = command_line_tokens(&command_line)
            .first()
            .cloned()
            .unwrap_or_default();
        if !is_java_executable(&executable) {
            continue;
        }
        if let Ok(pid) = pid.trim().parse::<u32>() {
            result.push(RawProcess {
                pid,
                executable,
                command_line,
                memory_bytes: rss.trim().parse::<u64>().unwrap_or(0) * 1024,
                started_at: None,
            });
        }
    }
    Ok(result)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn raw_processes() -> Result<Vec<RawProcess>> {
    Ok(Vec::new())
}

#[cfg(target_os = "windows")]
fn listening_ports() -> Result<HashMap<u32, Vec<u16>>> {
    let mut command = platform::java_command(Path::new("netstat.exe"));
    command.args(["-ano", "-p", "tcp"]);
    let bytes = capture_limited(&mut command, Duration::from_secs(20), 16 * 1024 * 1024)?;
    let text = String::from_utf8_lossy(&bytes);
    let mut map: HashMap<u32, Vec<u16>> = HashMap::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5
            || !fields[0].eq_ignore_ascii_case("tcp")
            || !fields[3].eq_ignore_ascii_case("listening")
        {
            continue;
        }
        let (Ok(pid), Some(port)) = (
            fields[4].parse::<u32>(),
            fields[1]
                .rsplit(':')
                .next()
                .and_then(|v| v.parse::<u16>().ok()),
        ) else {
            continue;
        };
        let ports = map.entry(pid).or_default();
        if !ports.contains(&port) {
            ports.push(port);
        }
    }
    for ports in map.values_mut() {
        ports.sort_unstable();
    }
    Ok(map)
}

#[cfg(target_os = "macos")]
fn listening_ports() -> Result<HashMap<u32, Vec<u16>>> {
    let mut command = platform::java_command(Path::new("lsof"));
    command.args(["-nP", "-iTCP", "-sTCP:LISTEN", "-F", "pn"]);
    let bytes = capture_limited(&mut command, Duration::from_secs(20), 16 * 1024 * 1024)?;
    let text = String::from_utf8_lossy(&bytes);
    // Reuse the pure parser per pid record to keep one parsing implementation.
    let mut pids = std::collections::HashSet::new();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix('p') {
            if let Ok(pid) = value.trim().parse::<u32>() {
                pids.insert(pid);
            }
        }
    }
    Ok(pids
        .into_iter()
        .map(|pid| (pid, parse_lsof_ports(&text, pid)))
        .collect())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn listening_ports() -> Result<HashMap<u32, Vec<u16>>> {
    Ok(HashMap::new())
}

fn match_jdk(config: &crate::model::Config, executable: &str) -> (Option<String>, Option<String>) {
    let Some(parent) = Path::new(executable).parent().and_then(Path::parent) else {
        return (None, None);
    };
    let parent_key = platform_path_key(parent);
    for jdk in &config.jdks {
        let key = platform_path_key(&jdk.path);
        if key == parent_key
            || platform_path_key(Path::new(executable)).starts_with(&format!("{key}\\"))
            || platform_path_key(Path::new(executable)).starts_with(&format!("{key}/"))
        {
            return (Some(jdk.id.clone()), Some(jdk.name.clone()));
        }
    }
    (None, None)
}

fn build_process(
    raw: RawProcess,
    ports: &HashMap<u32, Vec<u16>>,
    config: &crate::model::Config,
) -> JvmProcess {
    let parsed = parse_command_line(&raw.command_line);
    let (jdk_id, jdk_name) = match_jdk(config, &raw.executable);
    let mut ports = ports.get(&raw.pid).cloned().unwrap_or_default();
    if ports.is_empty() {
        if let Some(port) = parsed
            .server_port
            .as_ref()
            .and_then(|value| value.parse::<u16>().ok())
        {
            ports.push(port);
        }
    }
    JvmProcess {
        pid: raw.pid,
        display_name: parsed.display_name,
        command_line: raw.command_line,
        executable_path: raw.executable,
        memory_bytes: raw.memory_bytes,
        ports,
        started_at: raw.started_at,
        jdk_id,
        jdk_name,
        xmx: parsed.xmx,
        xms: parsed.xms,
        profile: parsed.profile,
        server_port: parsed.server_port,
    }
}

/// Read-only scan of running JVM processes including listening ports and JDK
/// attribution from the installed JDK registry.
pub fn processes_to_pretty_json(processes: &[JvmProcess]) -> Result<String> {
    Ok(serde_json::to_string_pretty(processes)?)
}

pub fn list_jvm_processes(store: &ConfigStore) -> Result<Vec<JvmProcess>> {
    let config = store.load()?;
    let processes = raw_processes()?;
    let ports = listening_ports().unwrap_or_default();
    let mut result: Vec<JvmProcess> = processes
        .into_iter()
        .map(|raw| build_process(raw, &ports, &config))
        .collect();
    result.sort_by_key(|process| process.pid);
    Ok(result)
}

fn find_process(pid: u32) -> Result<RawProcess> {
    if pid == 0 {
        return Err(Error::Invalid("Invalid process identifier".into()));
    }
    raw_processes()?
        .into_iter()
        .find(|process| process.pid == pid && is_java_executable(&process.executable))
        .ok_or_else(|| Error::Invalid(format!("PID {pid} is not a running JVM process")))
}

/// Terminate a JVM only after re-confirming that the PID still resolves to a
/// java/javaw executable. `force` maps to `taskkill /F` or `kill -KILL`.
pub fn terminate_jvm_process(pid: u32, force: bool) -> Result<()> {
    let process = find_process(pid)?;
    let mut command = {
        #[cfg(target_os = "windows")]
        {
            let mut command = platform::java_command(Path::new("taskkill.exe"));
            command.args(["/PID", &pid.to_string()]);
            if force {
                command.arg("/F");
            }
            command
        }
        #[cfg(target_os = "macos")]
        {
            let mut command = Command::new("kill");
            if force {
                command.arg("-KILL");
            } else {
                command.arg("-TERM");
            }
            command.arg(pid.to_string());
            command
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let _ = (process, force);
            return Err(Error::Invalid("Unsupported platform".into()));
        }
    };
    let status = command.status()?;
    if !status.success() {
        return Err(Error::Invalid(format!(
            "Failed to signal JVM process {pid} ({})",
            process.executable
        )));
    }
    Ok(())
}

fn jdk_home_for(store: &ConfigStore, pid: u32) -> Result<PathBuf> {
    let raw = find_process(pid)?;
    let config = store.load()?;
    let (jdk_id, _) = match_jdk(&config, &raw.executable);
    if let Some(id) = jdk_id {
        if let Some(jdk) = config.jdks.into_iter().find(|jdk| jdk.id == id) {
            return Ok(jdk.path);
        }
    }
    Path::new(&raw.executable)
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::Invalid("Cannot resolve the JVM home directory".into()))
}

/// Capture a thread dump using the JVM's own `jstack` (or `jcmd Thread.print`).
/// Bounded to 10 seconds and 16 MiB; never invokes a tool from PATH.
pub fn capture_thread_dump(store: &ConfigStore, pid: u32) -> Result<String> {
    let home = jdk_home_for(store, pid)?;
    let bin = home.join("bin");
    let jstack = bin.join(format!("jstack{}", std::env::consts::EXE_SUFFIX));
    let jcmd = bin.join(format!("jcmd{}", std::env::consts::EXE_SUFFIX));
    let mut command = if jstack.is_file() {
        let mut command = platform::java_command(&jstack);
        command.arg(pid.to_string());
        command
    } else if jcmd.is_file() {
        let mut command = platform::java_command(&jcmd);
        command.args([pid.to_string(), "Thread.print".into()]);
        command
    } else {
        return Err(Error::Invalid(
            "The JVM home does not provide jstack or jcmd".into(),
        ));
    };
    let bytes = capture_limited(&mut command, DUMP_TIMEOUT, MAX_DUMP_BYTES)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Persist a captured dump under `<JDECK_HOME>/dumps/` with a bounded name.
pub fn save_thread_dump(store: &ConfigStore, pid: u32, contents: &str) -> Result<PathBuf> {
    if pid == 0 || contents.is_empty() || contents.len() > MAX_DUMP_BYTES as usize {
        return Err(Error::Invalid("Invalid thread dump".into()));
    }
    let directory = store.home().join("dumps");
    fs::create_dir_all(&directory)?;
    let target = directory.join(format!("threaddump-{pid}-{}.txt", timestamp()?));
    let mut temporary = tempfile::NamedTempFile::new_in(&directory)?;
    use std::io::Write;
    temporary.write_all(contents.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(&target)
        .map_err(|error| Error::Io(error.error))?;
    Ok(target)
}

/// Human-readable memory value used by compact UI badges.
pub fn format_memory_mb(process: &JvmProcess) -> String {
    format!("{} MB", process.memory_mb())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jar_and_main_class_display_names_are_extracted() {
        let jar = parse_command_line(
            r#"java -Xmx1024m -Dspring.profiles.active=prod -cp "C:\libs\*" -jar C:\apps\service.jar --server.port=9090"#,
        );
        assert_eq!(jar.display_name, "service.jar");
        assert_eq!(jar.xmx.as_deref(), Some("1024m"));
        assert_eq!(jar.profile.as_deref(), Some("prod"));
        let main = parse_command_line(
            "java -Xms256m -Dserver.port=8081 --add-opens java.base/java.lang=ALL-UNNAMED com.acme.Main --flag",
        );
        assert_eq!(main.display_name, "com.acme.Main");
        assert_eq!(main.xms.as_deref(), Some("256m"));
        assert_eq!(main.server_port.as_deref(), Some("8081"));
        assert_eq!(parse_command_line("java").display_name, "java");
    }

    #[test]
    fn classpath_arguments_are_not_mistaken_for_main_classes() {
        let parsed =
            parse_command_line("java -classpath /tmp/classes:/tmp/lib/* com.example.App -Xmx2g");
        assert_eq!(parsed.display_name, "com.example.App");
        assert_eq!(parsed.xmx.as_deref(), Some("2g"));
        let quoted =
            parse_command_line(r#"java "-Dspring.profiles.active=dev,qa" -jar /opt/app.jar"#);
        assert_eq!(quoted.display_name, "app.jar");
        assert_eq!(quoted.profile.as_deref(), Some("dev,qa"));
        let inline = parse_command_line(
            "java --add-opens=java.base/java.lang=ALL-UNNAMED -javaagent:/opt/agent.jar -jar /opt/svc.jar",
        );
        assert_eq!(inline.display_name, "svc.jar");
    }

    #[test]
    fn netstat_and_lsof_listening_ports_are_parsed_for_the_requested_pid() {
        let netstat = "\
  TCP    0.0.0.0:8080            0.0.0.0:0              LISTENING       4124\n\
  TCP    [::]:8080              [::]:0                 LISTENING       4124\n\
  TCP    127.0.0.1:5354         0.0.0.0:0              LISTENING       900\n\
  TCP    0.0.0.0:1234            0.0.0.0:0              ESTABLISHED     4124\n";
        assert_eq!(parse_netstat_ports(netstat, 4124), vec![8080]);
        assert!(parse_netstat_ports(netstat, 7777).is_empty());
        let lsof = "\
p4124\nc java\nl3u\nn*:8080\nn127.0.0.1:8443\np900\nn*:5000\n";
        assert_eq!(parse_lsof_ports(lsof, 4124), vec![8080, 8443]);
        assert_eq!(parse_lsof_ports(lsof, 900), vec![5000]);
    }

    #[test]
    fn only_java_executables_pass_the_termination_guard() {
        for path in [
            "C:\\Program Files\\Java\\bin\\java.exe",
            "/usr/bin/java",
            "C:\\Java\\bin\\javaw.exe",
        ] {
            assert!(is_java_executable(path), "{path}");
        }
        for path in [
            "C:\\Windows\\System32\\cmd.exe",
            "/usr/bin/powershell",
            "C:\\Program Files\\Java\\bin\\jstack.exe",
            "",
        ] {
            assert!(!is_java_executable(path), "{path}");
        }
        // A PID that is not a JVM must be rejected without signalling anything.
        assert!(find_process(u32::MAX).is_err());
        assert!(find_process(0).is_err());
    }

    #[test]
    fn memory_badge_uses_megabytes() {
        let process = JvmProcess {
            pid: 1,
            display_name: "app".into(),
            command_line: "java".into(),
            executable_path: "java.exe".into(),
            memory_bytes: 3 * 1024 * 1024 + 512,
            ports: vec![],
            started_at: None,
            jdk_id: None,
            jdk_name: None,
            xmx: None,
            xms: None,
            profile: None,
            server_port: None,
        };
        assert_eq!(format_memory_mb(&process), "3 MB");
    }
}
