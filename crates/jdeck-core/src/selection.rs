//! Shared selection logic. Deliberately independent of manager/OS integration dependencies.
#[cfg(target_os = "windows")]
use crate::model::platform_path_key;
use crate::{
    model::{Config, GradleInstall, Jdk, MavenInstall},
    Error, Result,
};
use serde::Deserialize;
use std::{
    cmp::Ordering,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

pub const JAVA_TOOLS: [&str; 13] = [
    "java", "javac", "jar", "javadoc", "javap", "jshell", "jps", "jstack", "jmap", "jstat",
    "keytool", "jlink", "jpackage",
];

/// Tools deployed by the JDeck shim. `mvn` and `gradle` are appended so
/// existing deployments (whose manifest lists only JAVA_TOOLS or JAVA_TOOLS +
/// mvn) can be recognised and upgraded in place without touching unknown files.
pub const SHIM_TOOLS: [&str; 15] = [
    "java", "javac", "jar", "javadoc", "javap", "jshell", "jps", "jstack", "jmap", "jstat",
    "keytool", "jlink", "jpackage", "mvn", "gradle",
];

/// Manifest compatibility list for v0.4 deployments (before `gradle` was added).
pub const V04_SHIM_TOOLS: [&str; 14] = [
    "java", "javac", "jar", "javadoc", "javap", "jshell", "jps", "jstack", "jmap", "jstat",
    "keytool", "jlink", "jpackage", "mvn",
];

#[cfg(target_os = "windows")]
#[path = "selection/identity_windows.rs"]
mod identity_windows;

pub fn same_executable(a: &Path, b: &Path) -> std::io::Result<bool> {
    #[cfg(target_os = "windows")]
    {
        identity_windows::same_file(a, b)
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let a = a.metadata()?;
        let b = b.metadata()?;
        Ok(a.dev() == b.dev() && a.ino() == b.ino())
    }
    #[cfg(not(any(unix, target_os = "windows")))]
    {
        Ok(a.canonicalize()? == b.canonicalize()?)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionSource {
    Environment,
    VersionFile(PathBuf),
    Project(PathBuf),
    Global,
}

#[derive(Debug)]
pub struct Selection<'a> {
    pub jdk: &'a Jdk,
    pub source: SelectionSource,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalConfig {
    jdk_id: Option<String>,
    #[serde(alias = "version")]
    java_version: Option<String>,
    maven_id: Option<String>,
    maven_version: Option<String>,
    gradle_id: Option<String>,
    gradle_version: Option<String>,
}

fn parse_sdkmanrc_value(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            let raw = v.trim();
            if raw.is_empty() {
                return None;
            }
            // Strip SDKMAN vendor suffix like "21.0.2-tem" -> "21.0.2"
            let clean: String = raw
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '+' || *c == '_')
                .collect();
            if !clean.is_empty() {
                return Some(clean);
            }
        }
    }
    None
}

pub fn load_config(home: &Path) -> Result<Config> {
    Config::parse(&fs::read(home.join("config.json"))?, home)
}

/// Environment > nearest local file > longest containing mapping > global.
/// A bad explicit selection is an error, never a silent fallback to another JDK.
pub fn resolve<'a>(
    config: &'a Config,
    cwd: &Path,
    environment: Option<&OsStr>,
) -> Result<Selection<'a>> {
    if let Some(value) = environment {
        let value = value
            .to_str()
            .ok_or_else(|| Error::Invalid("JDECK_JAVA_VERSION is not valid Unicode".into()))?;
        return selected(config, value, SelectionSource::Environment);
    }
    let cwd = cwd.canonicalize()?;
    for directory in cwd.ancestors() {
        let path = directory.join(".java-version");
        match fs::read_to_string(&path) {
            Ok(text) => {
                let value = text
                    .lines()
                    .map(|line| line.split('#').next().unwrap_or("").trim())
                    .find(|line| !line.is_empty())
                    .ok_or_else(|| {
                        Error::Invalid(format!("Empty version file: {}", path.display()))
                    })?;
                return selected(config, value, SelectionSource::VersionFile(path));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let path = directory.join(".jdeck.json");
        match fs::read(&path) {
            Ok(bytes) => {
                let local: LocalConfig = serde_json::from_slice(&bytes)?;
                match (&local.jdk_id, &local.java_version) {
                    (Some(value), None) | (None, Some(value)) => {
                        return selected(config, value, SelectionSource::VersionFile(path));
                    }
                    (Some(_), Some(_)) => {
                        return Err(Error::Invalid(format!(
                            "{} specifies both jdk_id and java_version",
                            path.display()
                        )));
                    }
                    (None, None) => {
                        // A .jdeck.json that declares only maven/gradle fields does not override JDK.
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let sdkman = directory.join(".sdkmanrc");
        match fs::read_to_string(&sdkman) {
            Ok(text) => {
                if let Some(value) = parse_sdkmanrc_value(&text, "java") {
                    return selected(config, &value, SelectionSource::VersionFile(sdkman));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    if let Some(project) = config
        .projects
        .iter()
        .filter(|project| contains_path(&project.path, &cwd))
        .max_by_key(|project| project.path.components().count())
    {
        return selected(
            config,
            &project.jdk_id,
            SelectionSource::Project(project.path.clone()),
        );
    }
    let global = config.global_jdk_id.as_deref().ok_or_else(|| {
        Error::Invalid("No global JDK selected; select a JDK in JDeck first".into())
    })?;
    selected(config, global, SelectionSource::Global)
}

/// Resolve a Maven distribution with the documented precedence:
/// `JDECK_MAVEN_VERSION` > nearest `.jdeck.json` > containing project binding > global active Maven.
pub fn resolve_maven<'a>(
    config: &'a Config,
    cwd: &Path,
    environment: Option<&OsStr>,
) -> Result<&'a MavenInstall> {
    if let Some(value) = environment {
        let selector = value
            .to_str()
            .ok_or_else(|| Error::Invalid("JDECK_MAVEN_VERSION is not valid Unicode".into()))?;
        return select_maven(config, selector);
    }
    let cwd = cwd.canonicalize()?;
    for directory in cwd.ancestors() {
        let path = directory.join(".jdeck.json");
        match fs::read(&path) {
            Ok(bytes) => {
                let local: LocalConfig = serde_json::from_slice(&bytes)?;
                match (&local.maven_id, &local.maven_version) {
                    (Some(value), None) | (None, Some(value)) => {
                        return select_maven(config, value);
                    }
                    (Some(_), Some(_)) => {
                        return Err(Error::Invalid(format!(
                            "{} specifies both maven_id and maven_version",
                            path.display()
                        )));
                    }
                    (None, None) => (),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let sdkman = directory.join(".sdkmanrc");
        match fs::read_to_string(&sdkman) {
            Ok(text) => {
                if let Some(value) = parse_sdkmanrc_value(&text, "maven") {
                    return select_maven(config, &value);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    if let Some(project) = config
        .projects
        .iter()
        .filter(|project| contains_path(&project.path, &cwd))
        .max_by_key(|project| project.path.components().count())
    {
        if let Some(id) = project.maven_id.as_deref() {
            return select_maven(config, id);
        }
    }
    let active = config.active_maven_id.as_deref().ok_or_else(|| {
        Error::Invalid("No active Maven selected; select a Maven in JDeck first".into())
    })?;
    select_maven(config, active)
}

fn maven_matches(maven: &MavenInstall, selector: &str) -> bool {
    maven.id == selector
        || maven.version == selector
        || maven
            .alias
            .as_deref()
            .is_some_and(|alias| alias.eq_ignore_ascii_case(selector))
}

pub fn select_maven<'a>(config: &'a Config, selector: &str) -> Result<&'a MavenInstall> {
    let selector = selector.trim();
    if selector.is_empty() {
        return Err(Error::Invalid("Maven selector is empty".into()));
    }
    config
        .mavens
        .iter()
        .find(|maven| maven_matches(maven, selector))
        .ok_or_else(|| Error::Invalid(format!("No installed Maven matches '{selector}'")))
}

/// Resolve a Gradle distribution with the documented precedence:
/// `JDECK_GRADLE_VERSION` > nearest `.jdeck.json` > containing project binding > global active Gradle.
pub fn resolve_gradle<'a>(
    config: &'a Config,
    cwd: &Path,
    environment: Option<&OsStr>,
) -> Result<&'a GradleInstall> {
    if let Some(value) = environment {
        let selector = value
            .to_str()
            .ok_or_else(|| Error::Invalid("JDECK_GRADLE_VERSION is not valid Unicode".into()))?;
        return select_gradle(config, selector);
    }
    let cwd = cwd.canonicalize()?;
    for directory in cwd.ancestors() {
        let path = directory.join(".jdeck.json");
        match fs::read(&path) {
            Ok(bytes) => {
                let local: LocalConfig = serde_json::from_slice(&bytes)?;
                match (&local.gradle_id, &local.gradle_version) {
                    (Some(value), None) | (None, Some(value)) => {
                        return select_gradle(config, value);
                    }
                    (Some(_), Some(_)) => {
                        return Err(Error::Invalid(format!(
                            "{} specifies both gradle_id and gradle_version",
                            path.display()
                        )));
                    }
                    (None, None) => (),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
        let sdkman = directory.join(".sdkmanrc");
        match fs::read_to_string(&sdkman) {
            Ok(text) => {
                if let Some(value) = parse_sdkmanrc_value(&text, "gradle") {
                    return select_gradle(config, &value);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    if let Some(project) = config
        .projects
        .iter()
        .filter(|project| contains_path(&project.path, &cwd))
        .max_by_key(|project| project.path.components().count())
    {
        if let Some(id) = project.gradle_id.as_deref() {
            return select_gradle(config, id);
        }
    }
    let active = config.active_gradle_id.as_deref().ok_or_else(|| {
        Error::Invalid("No active Gradle selected; select a Gradle in JDeck first".into())
    })?;
    select_gradle(config, active)
}

fn gradle_matches(gradle: &GradleInstall, selector: &str) -> bool {
    gradle.id == selector
        || gradle.version == selector
        || gradle
            .alias
            .as_deref()
            .is_some_and(|alias| alias.eq_ignore_ascii_case(selector))
}

pub fn select_gradle<'a>(config: &'a Config, selector: &str) -> Result<&'a GradleInstall> {
    let selector = selector.trim();
    if selector.is_empty() {
        return Err(Error::Invalid("Gradle selector is empty".into()));
    }
    config
        .gradles
        .iter()
        .find(|gradle| gradle_matches(gradle, selector))
        .ok_or_else(|| Error::Invalid(format!("No installed Gradle matches '{selector}'")))
}

pub fn select_jdk<'a>(config: &'a Config, selector: &str) -> Result<&'a Jdk> {
    selected(config, selector, SelectionSource::Global).map(|selection| selection.jdk)
}

fn selected<'a>(
    config: &'a Config,
    selector: &str,
    source: SelectionSource,
) -> Result<Selection<'a>> {
    let selector = selector.trim();
    if selector.is_empty() {
        return Err(Error::Invalid("Java version selector is empty".into()));
    }
    let jdk = config
        .jdks
        .iter()
        .find(|jdk| jdk.id == selector || jdk.alias.as_deref() == Some(selector))
        .or_else(|| {
            config
                .jdks
                .iter()
                .filter(|jdk| version_matches(jdk, selector))
                .max_by(|a, b| compare_versions(&a.version, &b.version).then(a.id.cmp(&b.id)))
        })
        .ok_or_else(|| {
            Error::Invalid(format!(
                "No installed JDK matches '{selector}' ({source:?})"
            ))
        })?;
    Ok(Selection { jdk, source })
}

fn version_matches(jdk: &Jdk, selector: &str) -> bool {
    if selector.parse::<u32>().ok() == Some(jdk.major_version) {
        return true;
    }
    if !selector.starts_with(|c: char| c.is_ascii_digit()) {
        return false;
    }
    jdk.version == selector
        || jdk
            .version
            .strip_prefix(selector)
            .is_some_and(|suffix| suffix.starts_with(['.', '+', '-', '_']))
}

fn compare_versions(a: &str, b: &str) -> Ordering {
    fn key(version: &str) -> (Vec<u64>, bool, Vec<u64>) {
        let version = version.strip_prefix("1.").unwrap_or(version);
        let (core, build) = version.split_once('+').unwrap_or((version, ""));
        let numbers = |text: &str| {
            text.split(|c: char| !c.is_ascii_digit())
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<u64>().unwrap_or(0))
                .collect::<Vec<_>>()
        };
        (numbers(core), !core.contains("-ea"), numbers(build))
    }
    key(a).cmp(&key(b))
}

pub fn contains_path(parent: &Path, child: &Path) -> bool {
    let parent = parent
        .canonicalize()
        .unwrap_or_else(|_| parent.to_path_buf());
    #[cfg(target_os = "windows")]
    {
        let parent = platform_path_key(&parent).replace('/', "\\");
        let child = platform_path_key(child).replace('/', "\\");
        let parent = parent.trim_end_matches('\\');
        child == parent
            || child
                .strip_prefix(parent)
                .is_some_and(|suffix| suffix.starts_with('\\'))
    }
    #[cfg(not(target_os = "windows"))]
    {
        child.starts_with(parent)
    }
}

pub fn tool_from_argv0(argv0: &OsStr) -> Result<&'static str> {
    let name = Path::new(argv0)
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(|| Error::Invalid("Cannot determine Java tool name".into()))?;
    SHIM_TOOLS
        .iter()
        .copied()
        .find(|tool| name.eq_ignore_ascii_case(tool))
        .ok_or_else(|| {
            Error::Invalid(format!(
                "Invoke JDeck through a deployed JDeck tool, not '{name}'"
            ))
        })
}

pub fn config_home(executable: &Path) -> Result<PathBuf> {
    if let Some(shims) = executable.parent().filter(|path| {
        #[cfg(target_os = "windows")]
        {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("shims"))
        }
        #[cfg(not(target_os = "windows"))]
        {
            path.file_name() == Some(OsStr::new("shims"))
        }
    }) {
        if let Some(home) = shims.parent() {
            return Ok(home.to_path_buf());
        }
    }
    let home = std::env::var_os(if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    })
    .ok_or_else(|| Error::Invalid("Cannot locate JDeck configuration directory".into()))?;
    Ok(PathBuf::from(home).join(".jdeck"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{JdkSource, MavenInstall, MavenSource, Project};

    fn setup() -> (tempfile::TempDir, Config, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let cwd = temp.path().join("repo/child");
        fs::create_dir_all(&cwd).unwrap();
        let mut config = Config::new(temp.path());
        for (id, version, major) in [
            ("jdk8", "1.8.0_432", 8),
            ("jdk17old", "17.0.9", 17),
            ("jdk17", "17.0.10+7", 17),
            ("jdk21", "21+35", 21),
        ] {
            config.jdks.push(Jdk {
                id: id.into(),
                name: id.into(),
                version: version.into(),
                major_version: major,
                vendor: "test".into(),
                arch: "x86_64".into(),
                path: temp.path().join(id),
                source: JdkSource::Imported,
                size_bytes: 0,
                alias: (id == "jdk17").then(|| "prod-lts".into()),
                note: None,
            });
        }
        config.global_jdk_id = Some("jdk8".into());
        (temp, config, cwd)
    }

    #[test]
    fn complete_priority_chain_and_nearest_file() {
        let (temp, mut config, cwd) = setup();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk8");
        config.projects.push(Project {
            path: temp.path().join("repo"),
            jdk_id: "jdk17".into(),
            maven_id: None,
            gradle_id: None,
            tag: None,
        });
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk17");
        fs::write(temp.path().join("repo/.java-version"), "21\n").unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk21");
        fs::write(cwd.join(".jdeck.json"), r#"{"java_version":"17"}"#).unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk17");
        assert_eq!(
            resolve(&config, &cwd, Some(OsStr::new("8")))
                .unwrap()
                .jdk
                .id,
            "jdk8"
        );
        fs::write(cwd.join(".java-version"), "21 # nearest explicit file\n").unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk21");
    }

    #[test]
    fn longest_mapping_has_component_boundaries() {
        let (temp, mut config, cwd) = setup();
        config.projects = vec![
            Project {
                path: temp.path().into(),
                jdk_id: "jdk8".into(),
                maven_id: None,
                gradle_id: None,
                tag: None,
            },
            Project {
                path: temp.path().join("repo"),
                jdk_id: "jdk21".into(),
                maven_id: None,
                gradle_id: None,
                tag: None,
            },
        ];
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk21");
        assert!(!contains_path(
            &temp.path().join("repo"),
            &temp.path().join("repo-other")
        ));
        #[cfg(target_os = "windows")]
        assert!(contains_path(
            Path::new(r"C:\Work\Repo"),
            Path::new(r"c:\work\repo\child")
        ));
    }

    #[test]
    fn bad_explicit_selections_do_not_fall_back() {
        let (_temp, config, cwd) = setup();
        assert!(resolve(&config, &cwd, Some(OsStr::new("missing"))).is_err());
        assert!(resolve(&config, &cwd, Some(OsStr::new(""))).is_err());
        fs::write(cwd.join(".java-version"), "\n# no version").unwrap();
        assert!(resolve(&config, &cwd, None).is_err());
        fs::remove_file(cwd.join(".java-version")).unwrap();
        fs::write(
            cwd.join(".jdeck.json"),
            r#"{"jdk_id":"jdk8","version":"21"}"#,
        )
        .unwrap();
        assert!(resolve(&config, &cwd, None).is_err());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn config_home_accepts_windows_shims_case_variants() {
        for directory in ["shims", "Shims", "SHIMS", "sHiMs"] {
            let executable = Path::new(r"C:\JDeck").join(directory).join("java.exe");
            assert_eq!(
                config_home(&executable).unwrap(),
                PathBuf::from(r"C:\JDeck")
            );
        }
    }

    #[test]
    fn versions_sort_numerically_and_tool_names_are_restricted() {
        let (_temp, config, cwd) = setup();
        assert_eq!(
            resolve(&config, &cwd, Some(OsStr::new("17")))
                .unwrap()
                .jdk
                .id,
            "jdk17"
        );
        assert_eq!(
            resolve(&config, &cwd, Some(OsStr::new("1.8")))
                .unwrap()
                .jdk
                .id,
            "jdk8"
        );
        assert_eq!(tool_from_argv0(OsStr::new("JAVAC.exe")).unwrap(), "javac");
        assert!(tool_from_argv0(OsStr::new("powershell.exe")).is_err());
    }

    fn maven(id: &str, version: &str, root: &Path) -> MavenInstall {
        MavenInstall {
            id: id.into(),
            name: format!("Apache Maven {version}"),
            version: version.into(),
            path: root.join(id),
            source: MavenSource::Managed,
            size_bytes: 0,
            alias: None,
            note: None,
        }
    }

    #[test]
    fn maven_precedence_is_environment_then_project_then_global() {
        let (temp, mut config, cwd) = setup();
        config.mavens = vec![
            maven("maven-3.6.3", "3.6.3", temp.path()),
            maven("maven-3.9.9", "3.9.9", temp.path()),
        ];
        config.active_maven_id = Some("maven-3.6.3".into());
        assert_eq!(resolve_maven(&config, &cwd, None).unwrap().version, "3.6.3");
        config.projects.push(Project {
            path: temp.path().join("repo"),
            jdk_id: "jdk8".into(),
            maven_id: Some("maven-3.9.9".into()),
            gradle_id: None,
            tag: None,
        });
        assert_eq!(resolve_maven(&config, &cwd, None).unwrap().version, "3.9.9");
        assert_eq!(
            resolve_maven(&config, &cwd, Some(OsStr::new("3.6.3")))
                .unwrap()
                .version,
            "3.6.3"
        );
        assert_eq!(
            resolve_maven(&config, &cwd, Some(OsStr::new("maven-3.9.9")))
                .unwrap()
                .version,
            "3.9.9"
        );
        assert!(resolve_maven(&config, &cwd, Some(OsStr::new("4.0.0"))).is_err());
    }

    #[test]
    fn gradle_precedence_is_environment_then_project_then_global() {
        let (temp, mut config, cwd) = setup();
        config.gradles = vec![
            GradleInstall {
                id: "gradle-7.6.4".into(),
                name: "Gradle 7.6.4".into(),
                version: "7.6.4".into(),
                path: temp.path().join("gradle-7.6.4"),
                source: crate::model::GradleSource::Managed,
                size_bytes: 0,
                alias: None,
                note: None,
            },
            GradleInstall {
                id: "gradle-8.10.2".into(),
                name: "Gradle 8.10.2".into(),
                version: "8.10.2".into(),
                path: temp.path().join("gradle-8.10.2"),
                source: crate::model::GradleSource::Managed,
                size_bytes: 0,
                alias: None,
                note: None,
            },
        ];
        config.active_gradle_id = Some("gradle-7.6.4".into());
        assert_eq!(
            resolve_gradle(&config, &cwd, None).unwrap().version,
            "7.6.4"
        );
        config.projects.push(Project {
            path: temp.path().join("repo"),
            jdk_id: "jdk8".into(),
            maven_id: None,
            gradle_id: Some("gradle-8.10.2".into()),
            tag: None,
        });
        assert_eq!(
            resolve_gradle(&config, &cwd, None).unwrap().version,
            "8.10.2"
        );
        assert_eq!(
            resolve_gradle(&config, &cwd, Some(OsStr::new("7.6.4")))
                .unwrap()
                .version,
            "7.6.4"
        );
        assert!(resolve_gradle(&config, &cwd, Some(OsStr::new("9.9.9"))).is_err());
    }

    #[test]
    fn jdeck_json_supports_full_toolchain_without_breaking_partial_files() {
        let (temp, mut config, cwd) = setup();
        config.mavens = vec![maven("maven-3.9.9", "3.9.9", temp.path())];
        config.active_maven_id = Some("maven-3.9.9".into());
        config.gradles = vec![GradleInstall {
            id: "gradle-8.10.2".into(),
            name: "Gradle 8.10.2".into(),
            version: "8.10.2".into(),
            path: temp.path().join("gradle-8.10.2"),
            source: crate::model::GradleSource::Managed,
            size_bytes: 0,
            alias: None,
            note: None,
        }];
        config.active_gradle_id = Some("gradle-8.10.2".into());

        // Partial .jdeck.json declaring only maven/gradle does not break JDK resolution.
        fs::write(
            cwd.join(".jdeck.json"),
            r#"{"maven_version":"3.9.9","gradle_version":"8.10.2"}"#,
        )
        .unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk8");
        assert_eq!(resolve_maven(&config, &cwd, None).unwrap().version, "3.9.9");
        assert_eq!(
            resolve_gradle(&config, &cwd, None).unwrap().version,
            "8.10.2"
        );

        // Full toolchain file overrides all three.
        fs::write(
            cwd.join(".jdeck.json"),
            r#"{"java_version":"17","maven_version":"3.9.9","gradle_version":"8.10.2"}"#,
        )
        .unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk17");
        assert_eq!(resolve_maven(&config, &cwd, None).unwrap().version, "3.9.9");
        assert_eq!(
            resolve_gradle(&config, &cwd, None).unwrap().version,
            "8.10.2"
        );

        // Conflicting selectors are rejected explicitly.
        fs::write(
            cwd.join(".jdeck.json"),
            r#"{"maven_id":"maven-3.9.9","maven_version":"3.9.9"}"#,
        )
        .unwrap();
        assert!(resolve_maven(&config, &cwd, None).is_err());

        fs::write(
            cwd.join(".jdeck.json"),
            r#"{"gradle_id":"gradle-8.10.2","gradle_version":"8.10.2"}"#,
        )
        .unwrap();
        assert!(resolve_gradle(&config, &cwd, None).is_err());
    }

    #[test]
    fn sdkmanrc_provides_read_only_fallback_with_vendor_suffix_stripped() {
        let (temp, mut config, cwd) = setup();
        config.mavens = vec![maven("maven-3.9.9", "3.9.9", temp.path())];
        config.gradles = vec![GradleInstall {
            id: "gradle-8.10.2".into(),
            name: "Gradle 8.10.2".into(),
            version: "8.10.2".into(),
            path: temp.path().join("gradle-8.10.2"),
            source: crate::model::GradleSource::Managed,
            size_bytes: 0,
            alias: None,
            note: None,
        }];
        fs::write(
            cwd.join(".sdkmanrc"),
            "# team config\njava=21.0.0-tem\nmaven=3.9.9\ngradle=8.10.2\n",
        )
        .unwrap();
        assert_eq!(
            parse_sdkmanrc_value("java=21.0.2-tem\n", "java").as_deref(),
            Some("21.0.2")
        );
        assert_eq!(resolve_maven(&config, &cwd, None).unwrap().version, "3.9.9");
        assert_eq!(
            resolve_gradle(&config, &cwd, None).unwrap().version,
            "8.10.2"
        );
        fs::write(cwd.join(".sdkmanrc"), "java=21-tem\n").unwrap();
        assert_eq!(resolve(&config, &cwd, None).unwrap().jdk.id, "jdk21");
    }

    #[test]
    fn jdk_alias_resolves_like_id() {
        let (_temp, config, cwd) = setup();
        assert_eq!(
            resolve(&config, &cwd, Some(OsStr::new("prod-lts")))
                .unwrap()
                .jdk
                .id,
            "jdk17"
        );
    }
}
