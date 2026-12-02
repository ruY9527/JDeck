//! Actual persistent CMD, one PATH, desktop activation transactions, real JVMs.
#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use jdeck_core::{config::ConfigStore, scan, shims, terminal};
    use std::{
        fs,
        io::Write,
        path::PathBuf,
        process::Stdio,
        time::{Duration, Instant},
    };
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    if args.len() != 3 {
        return Err("Usage: validate_cmd_switch <shim> <jdk-a> <jdk-b>".into());
    }
    let temp = tempfile::tempdir()?;
    let store = ConfigStore::new(temp.path().join("profile"));
    store.initialize()?;
    let a = scan::import(&store, &args[1])?.jdks[0].clone();
    let b = scan::import(&store, &args[2])?
        .jdks
        .into_iter()
        .find(|jdk| jdk.id != a.id)
        .ok_or("Two JDKs required")?;
    shims::deploy(&store, &args[0])?;
    let output = tempfile::NamedTempFile::new()?;
    let capture = output.reopen()?;
    let executable =
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32")
            .join("cmd.exe");
    let mut child = jdeck_core::platform::java_command(&executable)
        .args(["/D", "/Q", "/K", "echo JDECK_CMD_READY"])
        .env(
            "PATH",
            terminal::session_path(&store, &std::env::var_os("PATH").unwrap_or_default())?,
        )
        .env_remove("JDECK_JAVA_VERSION")
        .current_dir(temp.path())
        .stdin(Stdio::piped())
        .stdout(capture.try_clone()?)
        .stderr(capture)
        .spawn()?;
    // Share one append position between stdout and stderr without seeking in the child.
    // Independent readers below reopen the file through its path.
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let mut input = child.stdin.take().ok_or("No CMD stdin")?;
        println!("Persistent CMD PID: {}", child.id());
        let mut previous_end = 0;
        for (index, jdk) in [&a, &b, &a].into_iter().enumerate() {
            shims::activate_for_desktop(&store, &jdk.id, temp.path())?;
            let marker = format!("JDECK_CMD_STEP_{index}_DONE");
            writeln!(
                input,
                "where java\r\njava -XshowSettings:properties -version\r\necho {marker}\r"
            )?;
            input.flush()?;
            let started = Instant::now();
            loop {
                let bytes = fs::read(output.path())?;
                let text = String::from_utf8_lossy(&bytes);
                if text[previous_end..].contains(&marker) {
                    let segment = &text[previous_end..];
                    let version = segment
                        .lines()
                        .find_map(|line| line.trim().strip_prefix("java.version = "))
                        .ok_or("No JVM version")?;
                    let home = segment
                        .lines()
                        .find_map(|line| line.trim().strip_prefix("java.home = "))
                        .ok_or("No JVM home")?;
                    if scan::major_version(version.trim())? != jdk.major_version
                        || PathBuf::from(home.trim()).canonicalize()? != jdk.path.canonicalize()?
                    {
                        return Err(format!("Wrong JVM: {segment}").into());
                    }
                    println!(
                        "Java {} | home={} | shim found={}",
                        version.trim(),
                        home.trim(),
                        segment.contains("shims\\java.exe")
                    );
                    if !segment.contains("shims\\java.exe") {
                        return Err("CMD did not resolve JDeck shims".into());
                    }
                    previous_end = text.len();
                    break;
                }
                if started.elapsed() > Duration::from_secs(15) {
                    return Err(format!("CMD timed out: {text}").into());
                }
                std::thread::sleep(Duration::from_millis(30));
            }
        }
        writeln!(input, "exit\r")?;
        input.flush()?;
        println!(
            "PASS: one real CMD, same PATH, Java {} -> {} -> {}",
            a.major_version, b.major_version, a.major_version
        );
        Ok(())
    })();
    if result.is_err() {
        eprintln!(
            "CMD output before failure: {}",
            String::from_utf8_lossy(&fs::read(output.path()).unwrap_or_default())
        );
    }
    let _ = child.kill();
    let _ = child.wait();
    result
}
#[cfg(not(windows))]
fn main() {
    println!("Persistent CMD acceptance requires Windows.");
}
