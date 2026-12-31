use jdeck_core::model::{Config, Jdk, JdkSource, Project};
use std::{fs, path::Path, process::Command};

fn java_home(stdout: &[u8]) -> Vec<u8> {
    let length = u32::from_le_bytes(stdout[..4].try_into().unwrap()) as usize;
    stdout[4..4 + length].to_vec()
}

#[cfg(target_os = "windows")]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(unix)]
fn path_bytes(path: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    path.as_os_str().as_bytes().to_vec()
}

#[test]
fn real_shim_switches_between_two_projects_and_the_global_jdk() {
    let temp = tempfile::tempdir().unwrap();
    let home = temp.path().join("isolated-jdeck-home");
    let shims = home.join("shims");
    fs::create_dir_all(&shims).unwrap();
    let shim = shims.join(format!("java{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_jdeck-shim"), &shim).unwrap();

    let probe_source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tool.rs");
    let probe = temp
        .path()
        .join(format!("probe{}", std::env::consts::EXE_SUFFIX));
    assert!(
        Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .arg(probe_source)
            .args(["--edition=2021", "-o"])
            .arg(&probe)
            .status()
            .unwrap()
            .success()
    );

    let mut config = Config::new(&home);
    for major in [8, 11, 21] {
        let path = temp.path().join(format!("jdk-{major}"));
        fs::create_dir_all(path.join("bin")).unwrap();
        fs::copy(
            &probe,
            path.join("bin")
                .join(format!("java{}", std::env::consts::EXE_SUFFIX)),
        )
        .unwrap();
        config.jdks.push(Jdk {
            id: format!("jdk-{major}"),
            name: format!("Fixture {major}"),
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
    config.global_jdk_id = Some("jdk-8".into());
    for (directory, jdk_id) in [("project-a", "jdk-11"), ("project-b", "jdk-21")] {
        let path = temp.path().join(directory);
        fs::create_dir(&path).unwrap();
        config.projects.push(Project {
            path,
            jdk_id: jdk_id.into(),
            maven_id: None,
            gradle_id: None,
            tag: None,
        });
    }
    fs::create_dir(home.join("backups")).unwrap();
    fs::write(
        home.join("config.json"),
        serde_json::to_vec_pretty(&config).unwrap(),
    )
    .unwrap();

    for (directory, major) in [("project-a", 11), ("project-b", 21), ("unbound", 8)] {
        let cwd = temp.path().join(directory);
        fs::create_dir_all(&cwd).unwrap();
        let output = Command::new(&shim)
            .current_dir(cwd)
            .env_remove("JDECK_JAVA_VERSION")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            java_home(&output.stdout),
            path_bytes(
                &config
                    .jdks
                    .iter()
                    .find(|jdk| jdk.major_version == major)
                    .unwrap()
                    .path
            )
        );
    }
}
