use jdeck_core::model::{Config, Jdk, JdkSource};
use std::{
    ffi::{OsStr, OsString},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::OnceLock,
};

fn os_bytes(value: &OsStr) -> Vec<u8> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        value.encode_wide().flat_map(u16::to_le_bytes).collect()
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        value.as_bytes().to_vec()
    }
}

fn probe() -> &'static Path {
    static PROBE: OnceLock<(tempfile::TempDir, PathBuf)> = OnceLock::new();
    &PROBE
        .get_or_init(|| {
            let directory = tempfile::tempdir().unwrap();
            let path = directory
                .path()
                .join(format!("tool{}", std::env::consts::EXE_SUFFIX));
            let status = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
                .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tool.rs"))
                .args(["--edition=2021", "-o"])
                .arg(&path)
                .status()
                .unwrap();
            assert!(
                status.success(),
                "Cannot compile the native I/O test fixture"
            );
            (directory, path)
        })
        .1
}

struct Fixture {
    _temp: tempfile::TempDir,
    home: PathBuf,
    cwd: PathBuf,
    config: Config,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("Java 环境 with spaces");
        let cwd = temp.path().join("project");
        fs::create_dir_all(home.join("shims")).unwrap();
        fs::create_dir_all(&cwd).unwrap();
        for tool in ["java", "javac"] {
            fs::copy(
                env!("CARGO_BIN_EXE_jdeck-shim"),
                home.join("shims")
                    .join(format!("{tool}{}", std::env::consts::EXE_SUFFIX)),
            )
            .unwrap();
        }
        let mut config = Config::new(&home);
        for major in [11, 21] {
            let path = temp.path().join(format!("JDK {major}"));
            fs::create_dir_all(path.join("bin")).unwrap();
            for tool in ["java", "javac"] {
                fs::copy(
                    probe(),
                    path.join("bin")
                        .join(format!("{tool}{}", std::env::consts::EXE_SUFFIX)),
                )
                .unwrap();
            }
            config.jdks.push(Jdk {
                id: format!("jdk{major}"),
                name: format!("I/O fixture {major}"),
                version: major.to_string(),
                major_version: major,
                vendor: "native-test-fixture".into(),
                arch: std::env::consts::ARCH.into(),
                path,
                source: JdkSource::Imported,
                size_bytes: 0,
                alias: None,
                note: None,
            });
        }
        config.global_jdk_id = Some("jdk11".into());
        let fixture = Self {
            _temp: temp,
            home,
            cwd,
            config,
        };
        fixture.save();
        fixture
    }
    fn save(&self) {
        fs::write(
            self.home.join("config.json"),
            serde_json::to_vec(&self.config).unwrap(),
        )
        .unwrap();
    }
    fn command(&self, tool: &str) -> Command {
        let mut command = Command::new(
            self.home
                .join("shims")
                .join(format!("{tool}{}", std::env::consts::EXE_SUFFIX)),
        );
        command
            .current_dir(&self.cwd)
            .env_remove("JDECK_JAVA_VERSION")
            .env("JAVA_HOME", "must-be-replaced");
        command
    }
    fn run(&self, tool: &str, arguments: &[OsString], input: &[u8], exit: i32) -> Output {
        let mut child = self
            .command(tool)
            .args(arguments)
            .env("JDECK_TEST_EXIT", exit.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    }
}

fn field(bytes: &mut &[u8]) -> Vec<u8> {
    let length = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let value = bytes[4..4 + length].to_vec();
    *bytes = &bytes[4 + length..];
    value
}

#[test]
fn preserves_native_argv_binary_stdio_java_home_and_exit_codes() {
    let fixture = Fixture::new();
    let mut args: Vec<OsString> = [
        "",
        "argument with spaces",
        "中文参数 ☕",
        "quotes\" and \\slashes\\",
        "&|<>^%!",
    ]
    .into_iter()
    .map(Into::into)
    .collect();
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStringExt;
        args.push(OsString::from_wide(&[0xd800, 0x61]));
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        args.push(OsString::from_vec(vec![0xff, b'a']));
    }
    let stdin = [0, 1, 2, 255, b'\n'];
    let output = fixture.run("javac", &args, &stdin, 37);
    assert_eq!(output.status.code(), Some(37));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr).trim(),
        "fixture-stderr"
    );
    let mut stdout = output.stdout.as_slice();
    assert_eq!(
        field(&mut stdout),
        os_bytes(fixture.config.jdks[0].path.as_os_str())
    );
    let count = u32::from_le_bytes(stdout[..4].try_into().unwrap());
    stdout = &stdout[4..];
    assert_eq!(count as usize, args.len());
    for arg in args {
        assert_eq!(field(&mut stdout), os_bytes(&arg));
    }
    assert_eq!(field(&mut stdout), stdin);
    assert!(stdout.is_empty());
    #[cfg(target_os = "windows")]
    assert_eq!(fixture.run("java", &[], &[], 301).status.code(), Some(301));
}

#[test]
fn config_hot_switch_and_explicit_overrides_work_without_parent_env_changes() {
    let mut fixture = Fixture::new();
    let first = fixture.run("java", &[], &[], 0);
    assert_eq!(
        field(&mut first.stdout.as_slice()),
        os_bytes(fixture.config.jdks[0].path.as_os_str())
    );
    fixture.config.global_jdk_id = Some("jdk21".into());
    fixture.save();
    let second = fixture.run("java", &[], &[], 0);
    assert_eq!(
        field(&mut second.stdout.as_slice()),
        os_bytes(fixture.config.jdks[1].path.as_os_str())
    );
    fs::write(fixture.cwd.join(".java-version"), "11\n").unwrap();
    let local = fixture.run("java", &[], &[], 0);
    assert_eq!(
        field(&mut local.stdout.as_slice()),
        os_bytes(fixture.config.jdks[0].path.as_os_str())
    );
    let environment = fixture
        .command("java")
        .env("JDECK_JAVA_VERSION", "21")
        .output()
        .unwrap();
    assert_eq!(environment.status.code(), Some(0));
    assert_eq!(
        field(&mut environment.stdout.as_slice()),
        os_bytes(fixture.config.jdks[1].path.as_os_str())
    );
}

#[test]
fn missing_commands_invalid_versions_and_hardlink_recursion_fail_clearly() {
    let fixture = Fixture::new();
    fs::remove_file(
        fixture.config.jdks[0]
            .path
            .join("bin")
            .join(format!("javac{}", std::env::consts::EXE_SUFFIX)),
    )
    .unwrap();
    let missing = fixture.command("javac").output().unwrap();
    assert_eq!(missing.status.code(), Some(127));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("does not provide javac"));
    let invalid = fixture
        .command("java")
        .env("JDECK_JAVA_VERSION", "99")
        .output()
        .unwrap();
    assert_eq!(invalid.status.code(), Some(127));
    let real = fixture.config.jdks[0]
        .path
        .join("bin")
        .join(format!("java{}", std::env::consts::EXE_SUFFIX));
    fs::remove_file(&real).unwrap();
    fs::hard_link(
        fixture
            .home
            .join("shims")
            .join(format!("java{}", std::env::consts::EXE_SUFFIX)),
        &real,
    )
    .unwrap();
    let recursion = fixture.command("java").output().unwrap();
    assert_eq!(recursion.status.code(), Some(127));
    assert!(String::from_utf8_lossy(&recursion.stderr).contains("recursively invoke"));
}
