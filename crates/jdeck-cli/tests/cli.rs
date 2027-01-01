use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "jdeck-cli-test-{}-{stamp}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Fixture {
    _temp: TestDir,
    root: PathBuf,
    home: PathBuf,
    profile: PathBuf,
    project: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = TestDir::new();
        let root = temp.path.clone();
        let home = root.join("jdeck-home");
        let profile = root.join("profile");
        let project = root.join("project");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&profile).unwrap();
        fs::create_dir_all(&project).unwrap();
        let old = root.join("jdk-17-old");
        let latest = root.join("jdk-17-latest");
        fake_jdk(&old, "17.0.9");
        fake_jdk(&latest, "17.0.10+7");
        let jdks = [
            jdk_json("jdk17-old", "17.0.9", &old),
            jdk_json("jdk17-latest", "17.0.10+7", &latest),
        ]
        .join(",\n");
        let config = format!(
            r#"{{
  "schema_version": 1,
  "revision": 0,
  "global_jdk_id": "jdk17-old",
  "jdks_dir": {},
  "sync_system_java_home": false,
  "jdks": [
{jdks}
  ],
  "projects": []
}}
"#,
            json_string(&home.join("jdks"))
        );
        fs::write(home.join("config.json"), config).unwrap();
        Self {
            _temp: temp,
            root,
            home,
            profile,
            project,
        }
    }

    fn command(&self, cwd: &Path, arguments: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_jdeck-cli"));
        command
            .args(arguments)
            .current_dir(cwd)
            .env("JDECK_HOME", &self.home)
            .env("HOME", &self.profile)
            .env("USERPROFILE", &self.profile)
            .env_remove("JDECK_JAVA_VERSION");
        command
    }

    fn run(&self, arguments: &[&str]) -> Output {
        self.run_in(&self.project, arguments)
    }

    fn run_in(&self, cwd: &Path, arguments: &[&str]) -> Output {
        self.command(cwd, arguments).output().unwrap()
    }
}

fn fake_jdk(home: &Path, version: &str) {
    fs::create_dir_all(home.join("bin")).unwrap();
    fs::create_dir_all(home.join("lib")).unwrap();
    for tool in ["java", "javac"] {
        fs::write(
            home.join(format!("bin/{tool}{}", std::env::consts::EXE_SUFFIX)),
            b"isolated fixture executable; never executed",
        )
        .unwrap();
    }
    fs::write(home.join("lib/modules"), b"runtime image fixture").unwrap();
    fs::write(
        home.join("release"),
        format!("JAVA_VERSION=\"{version}\"\nIMPLEMENTOR=\"JDeck CLI Test\"\nOS_ARCH=\"amd64\"\n"),
    )
    .unwrap();
}

fn json_string(path: &Path) -> String {
    format!(
        "\"{}\"",
        path.to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    )
}

fn jdk_json(id: &str, version: &str, path: &Path) -> String {
    format!(
        r#"    {{
      "id": "{id}",
      "name": "Fixture {version}",
      "version": "{version}",
      "major_version": 17,
      "vendor": "JDeck CLI Test",
      "arch": "x86_64",
      "path": {},
      "source": "imported",
      "size_bytes": 0
    }}"#,
        json_string(path)
    )
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "status={}\nstdout={}\nstderr={}",
        output.status,
        stdout(output),
        stderr(output)
    );
}

fn assert_failure(output: &Output) {
    assert!(
        !output.status.success(),
        "unexpected success\nstdout={}\nstderr={}",
        stdout(output),
        stderr(output)
    );
}

fn assert_list_markers(text: &str, id: &str, effective: &str, global: &str) {
    let line = text
        .lines()
        .find(|line| line.starts_with(&format!("{id}\t")))
        .unwrap_or_else(|| panic!("missing {id} in:\n{text}"));
    assert!(line.contains(&format!("effective={effective}")), "{line}");
    assert!(line.contains(&format!("global={global}")), "{line}");
}

#[test]
fn help_version_and_usage_errors() {
    let fixture = Fixture::new();
    for arguments in [&[][..], &["--help"][..]] {
        let output = fixture.run(arguments);
        assert_success(&output);
        let text = stdout(&output);
        assert!(text.contains("Usage:"));
        assert!(text.contains("local <id|major> [--file]"));
    }
    let output = fixture.run(&["--version"]);
    assert_success(&output);
    assert!(stdout(&output).contains(env!("CARGO_PKG_VERSION")));

    for arguments in [
        &["unknown"][..],
        &["use"][..],
        &["local"][..],
        &["local", "17", "--unknown"][..],
        &["doctor", "extra"][..],
    ] {
        let output = fixture.run(arguments);
        assert_failure(&output);
        assert!(stderr(&output).contains("jdeck-cli:"));
    }
}

#[test]
fn list_and_current_honor_global_and_environment() {
    let fixture = Fixture::new();
    for command in ["ls", "list"] {
        let output = fixture.run(&[command]);
        assert_success(&output);
        let text = stdout(&output);
        assert!(text.contains("jdk17-old"));
        assert!(text.contains("jdk17-latest"));
        assert!(text.contains("17.0.10+7"));
        assert_list_markers(&text, "jdk17-old", "*", "*");
        assert_list_markers(&text, "jdk17-latest", "-", "-");
    }

    let output = fixture.run(&["current"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("id=jdk17-old"));
    assert!(text.contains("source=global"));

    let output = fixture
        .command(&fixture.project, &["current"])
        .env("JDECK_JAVA_VERSION", "17")
        .output()
        .unwrap();
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("id=jdk17-latest"));
    assert!(text.contains("version=17.0.10+7"));
    assert!(text.contains("source=env"));
}

#[test]
fn list_tracks_project_version_file_and_environment_overrides() {
    let fixture = Fixture::new();
    assert_success(&fixture.run(&["local", "17"]));

    let output = fixture.run(&["ls"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_list_markers(&text, "jdk17-old", "-", "*");
    assert_list_markers(&text, "jdk17-latest", "*", "-");

    fs::write(fixture.project.join(".java-version"), "jdk17-old\n").unwrap();
    let output = fixture.run(&["list"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_list_markers(&text, "jdk17-old", "*", "*");
    assert_list_markers(&text, "jdk17-latest", "-", "-");

    let output = fixture
        .command(&fixture.project, &["ls"])
        .env("JDECK_JAVA_VERSION", "17")
        .output()
        .unwrap();
    assert_success(&output);
    let text = stdout(&output);
    assert_list_markers(&text, "jdk17-old", "-", "*");
    assert_list_markers(&text, "jdk17-latest", "*", "-");
}

#[test]
fn list_without_effective_selection_or_jdks_succeeds() {
    let fixture = Fixture::new();
    let config_path = fixture.home.join("config.json");
    let config = fs::read_to_string(&config_path).unwrap().replace(
        "\"global_jdk_id\": \"jdk17-old\"",
        "\"global_jdk_id\": null",
    );
    fs::write(&config_path, config).unwrap();

    let output = fixture.run(&["ls"]);
    assert_success(&output);
    let text = stdout(&output);
    assert_list_markers(&text, "jdk17-old", "-", "-");
    assert_list_markers(&text, "jdk17-latest", "-", "-");

    let empty_config = format!(
        r#"{{
  "schema_version": 1,
  "revision": 0,
  "global_jdk_id": null,
  "jdks_dir": {},
  "sync_system_java_home": false,
  "jdks": [],
  "projects": []
}}
"#,
        json_string(&fixture.home.join("jdks"))
    );
    fs::write(&config_path, empty_config).unwrap();
    let output = fixture.run(&["list"]);
    assert_success(&output);
    assert!(stdout(&output).is_empty());
}

#[test]
fn use_activates_latest_major_and_exact_id() {
    let fixture = Fixture::new();
    let output = fixture.run(&["use", "17"]);
    assert_success(&output);
    assert!(stdout(&output).contains("selected=jdk17-latest"));
    let output = fixture.run(&["current"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("id=jdk17-latest"));
    assert!(text.contains("source=global"));

    let output = fixture.run(&["use", "jdk17-old"]);
    assert_success(&output);
    assert!(stdout(&output).contains("selected=jdk17-old"));
    let output = fixture.run(&["current"]);
    assert_success(&output);
    assert!(stdout(&output).contains("id=jdk17-old"));
    assert_eq!(fs::read_dir(&fixture.profile).unwrap().count(), 0);
}

#[test]
fn local_projects_and_version_file_use_shared_selection() {
    let fixture = Fixture::new();
    let output = fixture.run(&["local", "17"]);
    assert_success(&output);
    assert!(stdout(&output).contains("id=jdk17-latest"));
    assert!(!fixture.project.join(".java-version").exists());

    let output = fixture.run(&["projects"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("jdk17-latest"));
    let canonical_project = fixture.project.canonicalize().unwrap();
    assert!(text.contains(&canonical_project.to_string_lossy().to_string()));

    let output = fixture.run(&["current"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("id=jdk17-latest"));
    assert!(text.contains("source=project"));

    let output = fixture.run(&["local", "jdk17-old", "--file"]);
    assert_success(&output);
    assert!(stdout(&output).contains("version_file=true"));
    assert_eq!(
        fs::read_to_string(fixture.project.join(".java-version")).unwrap(),
        "17\n"
    );
    let output = fixture.run(&["projects"]);
    assert_success(&output);
    assert!(stdout(&output).contains("jdk17-old"));

    let output = fixture.run(&["current"]);
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("id=jdk17-latest"));
    assert!(text.contains("source=.java-version"));
}

#[test]
fn doctor_is_read_only_and_reports_findings() {
    let fixture = Fixture::new();
    let empty_path = fixture.root.join("empty-path");
    fs::create_dir(&empty_path).unwrap();
    let before = fs::read(fixture.home.join("config.json")).unwrap();
    let output = fixture
        .command(&fixture.project, &["doctor"])
        .env("PATH", &empty_path)
        .output()
        .unwrap();
    assert_success(&output);
    let text = stdout(&output);
    assert!(text.contains("score="));
    assert!(text.contains("shims"));
    assert!(text.contains("[error]"));
    assert_eq!(fs::read(fixture.home.join("config.json")).unwrap(), before);
    assert_eq!(fs::read_dir(&fixture.profile).unwrap().count(), 0);
}

#[test]
fn unknown_selectors_fail_on_stderr() {
    let fixture = Fixture::new();
    for arguments in [&["use", "99"][..], &["local", "missing"][..]] {
        let output = fixture.run(arguments);
        assert_failure(&output);
        assert!(stderr(&output).contains("No installed JDK matches"));
    }
}

#[test]
fn json_list_commands_emit_valid_json() {
    let fixture = Fixture::new();
    for args in [
        &["ls", "--json"][..],
        &["projects", "--json"][..],
        &["maven", "ls", "--json"][..],
        &["gradle", "ls", "--json"][..],
        &["doctor", "--json"][..],
        &["status", "--json"][..],
        &["status", "--disk", "--json"][..],
        &["backups", "--json"][..],
    ] {
        let output = fixture.run(args);
        assert_success(&output);
        let parsed: serde_json::Value = serde_json::from_str(&stdout(&output))
            .unwrap_or_else(|e| panic!("invalid JSON for {args:?}: {e}\n{}", stdout(&output)));
        assert!(parsed.is_array() || parsed.is_object());
    }
}

#[test]
fn jdk_alias_and_note_update_and_display_in_ls() {
    let fixture = Fixture::new();
    let set_alias = fixture.run(&["jdk", "alias", "jdk17-latest", "work"]);
    assert_success(&set_alias);
    assert!(stdout(&set_alias).contains("alias=work"));

    let set_note = fixture.run(&["jdk", "note", "jdk17-latest", "primary"]);
    assert_success(&set_note);
    assert!(stdout(&set_note).contains("note=primary"));

    let ls = fixture.run(&["ls"]);
    assert_success(&ls);
    assert!(stdout(&ls).contains("alias=work"));

    let cleared = fixture.run(&["jdk", "alias", "jdk17-latest", "--clear"]);
    assert_success(&cleared);
    assert!(stdout(&cleared).contains("alias=\n"));
}

#[test]
fn doctor_strict_exits_nonzero_on_findings() {
    let fixture = Fixture::new();
    let empty_path = fixture.root.join("empty-path-strict");
    fs::create_dir(&empty_path).unwrap();
    let output = fixture
        .command(&fixture.project, &["doctor", "--strict"])
        .env("PATH", &empty_path)
        .output()
        .unwrap();
    assert_failure(&output);
    assert!(stdout(&output).contains("score="));
}

#[test]
fn env_outputs_shell_specific_exports() {
    let fixture = Fixture::new();
    let sh = fixture.run(&["env", "--shell", "sh"]);
    assert_success(&sh);
    assert!(stdout(&sh).contains("export JAVA_HOME="));
    assert!(stdout(&sh).contains("export PATH="));

    let pwsh = fixture.run(&["env", "--shell", "pwsh"]);
    assert_success(&pwsh);
    assert!(stdout(&pwsh).contains("$env:JAVA_HOME ="));

    let cmd = fixture.run(&["env", "--shell", "cmd"]);
    assert_success(&cmd);
    assert!(stdout(&cmd).contains("set \"JAVA_HOME="));
}

#[test]
fn completions_emit_scripts_for_all_shells() {
    let fixture = Fixture::new();
    let bash = fixture.run(&["completions", "bash"]);
    assert_success(&bash);
    assert!(stdout(&bash).contains("complete -F _jdeck_cli jdeck-cli"));

    let zsh = fixture.run(&["completions", "zsh"]);
    assert_success(&zsh);
    assert!(stdout(&zsh).contains("#compdef jdeck-cli"));

    let pwsh = fixture.run(&["completions", "pwsh"]);
    assert_success(&pwsh);
    assert!(stdout(&pwsh).contains("Register-ArgumentCompleter"));
}

#[test]
fn init_refuses_overwrite_without_force_and_allows_force() {
    let fixture = Fixture::new();
    let first = fixture.run(&["init", "--jdk", "17", "--maven", "3.9.9"]);
    assert_success(&first);
    let content = fs::read_to_string(fixture.project.join(".jdeck.json")).unwrap();
    assert!(content.contains("\"java_version\": \"17\""));
    assert!(content.contains("\"maven_version\": \"3.9.9\""));

    let refused = fixture.run(&["init", "--jdk", "21"]);
    assert_failure(&refused);
    assert!(stderr(&refused).contains("--force"));

    let forced = fixture.run(&["init", "--jdk", "21", "--force"]);
    assert_success(&forced);
    let updated = fs::read_to_string(fixture.project.join(".jdeck.json")).unwrap();
    assert!(updated.contains("\"java_version\": \"21\""));
}

#[test]
fn current_json_and_projects_tag_work_end_to_end() {
    let fixture = Fixture::new();
    let current = fixture.run(&["current", "--json"]);
    assert_success(&current);
    let current_text = stdout(&current);
    assert!(current_text.contains("\"id\": \"jdk17-old\""));
    assert!(current_text.contains("\"source\": \"global\""));
    assert!(current_text.contains("\"major\": 17"));

    assert_success(&fixture.run(&["local", "17"]));
    let name = fixture.project.file_name().unwrap().to_str().unwrap();
    let tagged = fixture.run(&["projects", "tag", name, "work"]);
    assert_success(&tagged);
    assert!(stdout(&tagged).contains("tag=work"));

    let filtered = fixture.run(&["projects", "--tag", "work", "--json"]);
    assert_success(&filtered);
    let filtered_text = stdout(&filtered);
    assert!(filtered_text.contains("\"tag\": \"work\""));

    let other = fixture.run(&["projects", "--tag", "missing"]);
    assert_success(&other);
    assert!(stdout(&other).trim().is_empty());

    let cleared = fixture.run(&["projects", "tag", name, "--clear"]);
    assert_success(&cleared);
    assert!(stdout(&cleared).contains("tag=\n") || stdout(&cleared).trim_end().ends_with("tag="));
}

#[test]
fn snapshot_export_out_refuses_overwrite_and_doctor_fix_dry_runs() {
    let fixture = Fixture::new();
    let out = fixture.project.join("snap.json");
    let first = fixture.run(&["snapshot", "export", "--out", out.to_str().unwrap()]);
    assert_success(&first);
    assert!(out.is_file());

    let refused = fixture.run(&["snapshot", "export", "--out", out.to_str().unwrap()]);
    assert_failure(&refused);
    assert!(stderr(&refused).contains("--force"));

    let forced = fixture.run(&[
        "snapshot",
        "export",
        "--out",
        out.to_str().unwrap(),
        "--force",
    ]);
    assert_success(&forced);

    let diff = fixture.run(&["snapshot", "diff", out.to_str().unwrap()]);
    assert_success(&diff);

    let fix_preview = fixture.run(&["doctor", "--fix"]);
    assert_success(&fix_preview);
    assert!(stdout(&fix_preview).contains("dry_run=true"));
}

#[test]
fn jdk_show_and_backups_kind_work_end_to_end() {
    let fixture = Fixture::new();
    let show = fixture.run(&["jdk", "show", "jdk17-old", "--json"]);
    assert_success(&show);
    let text = stdout(&show);
    assert!(text.contains("\"id\": \"jdk17-old\""));
    assert!(text.contains("\"projects\": ["));

    let bkp_dir = fixture.home.join("backups");
    fs::create_dir_all(&bkp_dir).unwrap();
    fs::write(bkp_dir.join("maven-settings.xml.bak"), "<settings/>").unwrap();
    fs::write(bkp_dir.join("env-test.json"), "{}").unwrap();

    let filtered = fixture.run(&["backups", "--kind", "maven", "--json"]);
    assert_success(&filtered);
    let out = stdout(&filtered);
    assert!(out.contains("maven-settings.xml.bak"));
    assert!(!out.contains("env-test.json"));
}

#[test]
fn m80_cli_show_path_compact_env_json_and_doctor_summary() {
    let fixture = Fixture::new();
    let jdk_path = fixture.run(&["jdk", "path", "jdk17-old"]);
    assert_success(&jdk_path);
    assert!(!stdout(&jdk_path).trim().is_empty());

    let compact = fixture.run(&["status", "--compact"]);
    assert_success(&compact);
    let c = stdout(&compact);
    assert!(c.contains("java=17"));
    assert!(c.contains("mvn="));

    let env_json = fixture.run(&["env", "--json"]);
    assert_success(&env_json);
    assert!(stdout(&env_json).contains("\"JAVA_HOME\":"));
    assert!(stdout(&env_json).contains("\"SHIMS_DIR\":"));

    let summary = fixture.run(&["doctor", "--summary"]);
    assert_success(&summary);
    assert!(stdout(&summary).contains("score="));
    assert!(stdout(&summary).contains("passed="));

    assert_success(&fixture.run(&["local", "17"]));
    let name = fixture.project.file_name().unwrap().to_str().unwrap();
    let show = fixture.run(&["projects", "show", name, "--json"]);
    assert_success(&show);
    assert!(stdout(&show).contains("jdk17-latest"));
}
