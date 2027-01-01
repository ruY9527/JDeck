//! Isolated real-shim test for Maven hot switching. Only temporary fixtures
//! are created; no system Maven, JDK, profile or PATH is modified.

use jdeck_core::model::{Config, Jdk, JdkSource, MavenInstall, MavenSource, Project};
use std::{fs, path::Path, process::Command};

struct Fixture {
    _temp: tempfile::TempDir,
    home: std::path::PathBuf,
    cwd: std::path::PathBuf,
    config: Config,
    mavens: Vec<(String, std::path::PathBuf)>,
}

fn make_maven(root: &Path, version: &str) -> std::path::PathBuf {
    let path = root.join(format!("apache-maven-{version}"));
    fs::create_dir_all(path.join("bin")).unwrap();
    fs::create_dir_all(path.join("lib")).unwrap();
    #[cfg(target_os = "windows")]
    {
        fs::write(
            path.join("bin").join("mvn.cmd"),
            "@echo off\r\necho M2_HOME=%M2_HOME%\r\necho MAVEN_HOME=%MAVEN_HOME%\r\necho JAVA_HOME=%JAVA_HOME%\r\necho ARGS=%*\r\n",
        )
        .unwrap();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let script = "#!/bin/sh\nprintf 'M2_HOME=%s\\n' \"$M2_HOME\"\nprintf 'MAVEN_HOME=%s\\n' \"$MAVEN_HOME\"\nprintf 'JAVA_HOME=%s\\n' \"$JAVA_HOME\"\nprintf 'ARGS=%s\\n' \"$*\"\n";
        let script_path = path.join("bin").join("mvn");
        fs::write(&script_path, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::write(
        path.join("lib").join(format!("maven-core-{version}.jar")),
        b"fixture",
    )
    .unwrap();
    path
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("jdeck home");
        let cwd = temp.path().join("project with spaces");
        fs::create_dir_all(home.join("shims")).unwrap();
        fs::create_dir_all(&cwd).unwrap();
        fs::copy(
            env!("CARGO_BIN_EXE_jdeck-shim"),
            home.join("shims")
                .join(format!("mvn{}", std::env::consts::EXE_SUFFIX)),
        )
        .unwrap();

        let mut config = Config::new(&home);
        let jdk_path = temp.path().join("JDK 21");
        fs::create_dir_all(jdk_path.join("bin")).unwrap();
        config.jdks.push(Jdk {
            id: "jdk21".into(),
            name: "Fixture JDK 21".into(),
            version: "21".into(),
            major_version: 21,
            vendor: "fixture".into(),
            arch: std::env::consts::ARCH.into(),
            path: jdk_path,
            source: JdkSource::Imported,
            size_bytes: 0,
            alias: None,
            note: None,
        });
        config.global_jdk_id = Some("jdk21".into());

        let mut mavens = Vec::new();
        for version in ["3.6.3", "3.9.9"] {
            let path = make_maven(temp.path(), version);
            config.mavens.push(MavenInstall {
                id: format!("maven-{version}"),
                name: format!("Apache Maven {version}"),
                version: version.into(),
                path: path.clone(),
                source: MavenSource::Managed,
                size_bytes: 0,
                alias: None,
                note: None,
            });
            mavens.push((version.to_string(), path));
        }
        config.active_maven_id = Some("maven-3.6.3".into());
        let fixture = Self {
            _temp: temp,
            home,
            cwd,
            config,
            mavens,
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

    fn run(&self, env_version: Option<&str>) -> String {
        let mut command = Command::new(
            self.home
                .join("shims")
                .join(format!("mvn{}", std::env::consts::EXE_SUFFIX)),
        );
        command
            .current_dir(&self.cwd)
            .env_remove("JDECK_MAVEN_VERSION")
            .env_remove("JDECK_JAVA_VERSION")
            .args(["-q", "-Dsimple"]);
        if let Some(version) = env_version {
            command.env("JDECK_MAVEN_VERSION", version);
        }
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "mvn shim failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

#[test]
fn real_maven_shim_hot_switches_and_injects_maven_and_java_homes() {
    let mut fixture = Fixture::new();
    let jdk_home = &fixture.config.jdks[0].path;

    let output = fixture.run(None);
    assert!(
        output.contains(&format!("M2_HOME={}", fixture.mavens[0].1.display())),
        "{output}"
    );
    assert!(
        output.contains(&format!("MAVEN_HOME={}", fixture.mavens[0].1.display())),
        "{output}"
    );
    assert!(
        output.contains(&format!("JAVA_HOME={}", jdk_home.display())),
        "{output}"
    );
    assert!(output.contains("-Dsimple"), "{output}");

    fixture.config.active_maven_id = Some("maven-3.9.9".into());
    fixture.save();
    let output = fixture.run(None);
    assert!(
        output.contains(&format!("M2_HOME={}", fixture.mavens[1].1.display())),
        "{output}"
    );

    // Environment override wins over the global active selection.
    let output = fixture.run(Some("3.6.3"));
    assert!(
        output.contains(&format!("M2_HOME={}", fixture.mavens[0].1.display())),
        "{output}"
    );

    fixture.config.active_maven_id = Some("maven-3.6.3".into());
    fixture.save();
    let output = fixture.run(None);
    assert!(
        output.contains(&format!("M2_HOME={}", fixture.mavens[0].1.display())),
        "{output}"
    );

    // Project binding takes precedence over the global selection.
    fixture.config.active_maven_id = Some("maven-3.6.3".into());
    fixture.config.projects.push(Project {
        path: fixture.cwd.clone(),
        jdk_id: "jdk21".into(),
        maven_id: Some("maven-3.9.9".into()),
        gradle_id: None,
        tag: None,
    });
    fixture.save();
    let output = fixture.run(None);
    assert!(
        output.contains(&format!("M2_HOME={}", fixture.mavens[1].1.display())),
        "{output}"
    );
}
