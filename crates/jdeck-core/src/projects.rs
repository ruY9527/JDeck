use crate::{
    config::ConfigStore,
    model::{platform_path_key, Config, Jdk, Project},
    Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectInspection {
    pub path: PathBuf,
    pub name: String,
    pub build_system: String,
    pub recommended_major: Option<u32>,
    pub recommendation_source: Option<String>,
    pub existing_version_file: Option<String>,
    #[serde(default)]
    pub wrapper_hint: Option<String>,
    #[serde(default)]
    pub declared_maven: Option<String>,
    #[serde(default)]
    pub declared_gradle: Option<String>,
    #[serde(default)]
    pub wrapper_maven_version: Option<String>,
    #[serde(default)]
    pub wrapper_gradle_version: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Matched,
    Mismatch,
    MissingJdk,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectListItem {
    pub binding: Project,
    pub inspection: Option<ProjectInspection>,
    pub directory_exists: bool,
    pub bound_jdk: Option<Jdk>,
    pub recommendation_status: Option<ProjectStatus>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalConfig {
    jdk_id: Option<String>,
    #[serde(alias = "version")]
    java_version: Option<String>,
    #[allow(dead_code)]
    maven_id: Option<String>,
    #[allow(dead_code)]
    maven_version: Option<String>,
    #[allow(dead_code)]
    gradle_id: Option<String>,
    #[allow(dead_code)]
    gradle_version: Option<String>,
}

fn same_path(a: &Path, b: &Path) -> bool {
    platform_path_key(a) == platform_path_key(b)
}

fn checked_directory(path: &Path) -> Result<PathBuf> {
    if !path.is_absolute() {
        return Err(Error::Invalid("Project path must be absolute".into()));
    }
    let path = path.canonicalize()?;
    if !path.is_dir() {
        return Err(Error::Invalid("Project path is not a directory".into()));
    }
    Ok(path)
}

fn first_nonempty_line(text: &str) -> Option<&str> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .find(|line| !line.is_empty())
}

fn major(value: &str) -> Result<u32> {
    let value = value.trim().trim_matches(['"', '\'']);
    let value = value
        .strip_prefix("1.")
        .and_then(|rest| rest.split('.').next())
        .unwrap_or(value);
    let digits: String = value.chars().take_while(char::is_ascii_digit).collect();
    let major = digits
        .parse::<u32>()
        .map_err(|_| Error::Invalid(format!("Invalid Java major version: {value}")))?;
    if major == 0 {
        return Err(Error::Invalid("Java major version must be positive".into()));
    }
    Ok(major)
}

fn element(text: &str, tag: &str) -> Option<String> {
    let start_tag = format!("<{tag}>");
    let start = text.find(&start_tag)? + start_tag.len();
    let end = text[start..].find(&format!("</{tag}>"))? + start;
    Some(text[start..end].trim().to_owned())
}

fn resolved_property(text: &str, value: &str) -> Option<String> {
    if let Some(property) = value
        .strip_prefix("${")
        .and_then(|value| value.strip_suffix('}'))
    {
        return element(text, property.trim()).or_else(|| Some(value.to_owned()));
    }
    Some(value.to_owned())
}

fn pom_major(text: &str) -> Option<(u32, String)> {
    for property in [
        "maven.compiler.release",
        "maven.compiler.source",
        "java.version",
    ] {
        if let Some(value) =
            element(text, property).and_then(|value| resolved_property(text, &value))
        {
            if let Ok(major) = major(&value) {
                return Some((major, format!("pom.xml · {property}")));
            }
        }
    }
    for property in ["release", "source"] {
        let needle = format!("<{property}>");
        let mut rest = text;
        while let Some(start) = rest.find(&needle) {
            let after = &rest[start..];
            let Some(value) = element(after, property) else {
                break;
            };
            if let Some(value) = resolved_property(text, &value) {
                if let Ok(major) = major(&value) {
                    return Some((major, format!("pom.xml · compiler {property}")));
                }
            }
            rest = &after[needle.len()..];
        }
    }
    None
}

fn assignment_after(text: &str, needle: &str) -> Option<String> {
    let start = text.find(needle)? + needle.len();
    let tail = text[start..].trim_start();
    if let Some(tail) = tail.strip_prefix('(') {
        let end = tail.find(')')?;
        return Some(tail[..end].trim().to_owned());
    }
    let tail = tail.strip_prefix('=').unwrap_or(tail).trim_start();
    Some(
        tail.lines()
            .next()
            .unwrap_or("")
            .split('#')
            .next()
            .unwrap_or("")
            .split("//")
            .next()
            .unwrap_or("")
            .trim()
            .trim_end_matches(',')
            .to_owned(),
    )
}

fn gradle_major(text: &str) -> Option<(u32, String)> {
    for (needle, source) in [
        ("JavaLanguageVersion.of", "Gradle JavaLanguageVersion"),
        ("sourceCompatibility", "Gradle sourceCompatibility"),
        ("targetCompatibility", "Gradle targetCompatibility"),
    ] {
        let mut rest = text;
        while let Some(start) = rest.find(needle) {
            let after = &rest[start..];
            if let Some(value) = assignment_after(after, needle) {
                let value = value
                    .trim_matches(|character| character == '"' || character == '\'')
                    .trim_start_matches("JavaVersion.VERSION_");
                let value = if value == "1_8" { "8" } else { value };
                if let Ok(major) = major(value) {
                    return Some((major, source.into()));
                }
            }
            rest = &after[needle.len()..];
        }
    }
    None
}

pub fn inspect_project(dir: impl AsRef<Path>) -> Result<ProjectInspection> {
    let path = checked_directory(dir.as_ref())?;
    let local_path = path.join(".jdeck.json");
    let version_path = path.join(".java-version");
    let existing_version_file = if version_path.is_file() {
        Some(version_path.to_string_lossy().into_owned())
    } else if local_path.is_file() {
        Some(local_path.to_string_lossy().into_owned())
    } else {
        None
    };
    // Same precedence as `selection::resolve`: within one directory the
    // `.java-version` file wins over `.jdeck.json`.
    let local_recommendation = if version_path.is_file() {
        let text = fs::read_to_string(&version_path)?;
        let selector = first_nonempty_line(&text)
            .ok_or_else(|| Error::Invalid("Empty .java-version".into()))?;
        major(selector)
            .ok()
            .map(|major| (major, ".java-version".into()))
    } else if local_path.is_file() {
        let local: LocalConfig = serde_json::from_slice(&fs::read(&local_path)?)?;
        match (&local.jdk_id, &local.java_version) {
            (Some(selector), None) | (None, Some(selector)) => major(selector)
                .ok()
                .map(|major| (major, ".jdeck.json".into())),
            (Some(_), Some(_)) => {
                return Err(Error::Invalid(
                    ".jdeck.json specifies both jdk_id and java_version".into(),
                ));
            }
            (None, None) => None,
        }
    } else {
        None
    };
    let gradle_path = if path.join("build.gradle.kts").is_file() {
        Some(path.join("build.gradle.kts"))
    } else if path.join("build.gradle").is_file() {
        Some(path.join("build.gradle"))
    } else {
        None
    };
    let build_recommendation = if path.join("pom.xml").is_file() {
        pom_major(&fs::read_to_string(path.join("pom.xml"))?)
    } else if let Some(gradle) = &gradle_path {
        gradle_major(&fs::read_to_string(gradle)?)
    } else {
        None
    };
    let (recommended_major, recommendation_source) = build_recommendation
        .or(local_recommendation)
        .map_or((None, None), |(major, source)| (Some(major), Some(source)));
    let (declared_maven, declared_gradle) = if local_path.is_file() {
        let local: LocalConfig = serde_json::from_slice(&fs::read(&local_path)?)?;
        (
            local.maven_version.or(local.maven_id),
            local.gradle_version.or(local.gradle_id),
        )
    } else {
        (None, None)
    };
    let (wrapper_hint, wrapper_maven_version, wrapper_gradle_version) = detect_wrapper(&path);
    Ok(ProjectInspection {
        name: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
        build_system: if path.join("pom.xml").is_file() {
            "maven".into()
        } else if gradle_path.is_some() {
            "gradle".into()
        } else {
            "unknown".into()
        },
        path,
        recommended_major,
        recommendation_source,
        existing_version_file,
        wrapper_hint,
        declared_maven,
        declared_gradle,
        wrapper_maven_version,
        wrapper_gradle_version,
    })
}

fn detect_wrapper(project: &Path) -> (Option<String>, Option<String>, Option<String>) {
    let mut gradle_ver = None;
    let mut maven_ver = None;
    let mut hint = None;
    let gradle_props = project.join("gradle/wrapper/gradle-wrapper.properties");
    if gradle_props.is_file() {
        if let Ok(text) = fs::read_to_string(&gradle_props) {
            for line in text.lines() {
                let line = line.trim();
                if let Some(url) = line.strip_prefix("distributionUrl=") {
                    if let Some(pos) = url.find("gradle-") {
                        let rest = &url[pos + 7..];
                        let version: String = rest
                            .chars()
                            .take_while(|c| c.is_ascii_digit() || *c == '.')
                            .collect();
                        if !version.is_empty() {
                            gradle_ver = Some(version.clone());
                            hint = Some(format!("gradlew {version}"));
                            break;
                        }
                    }
                }
            }
        }
        if hint.is_none() {
            hint = Some("gradlew".into());
        }
    }
    let maven_props = project.join(".mvn/wrapper/maven-wrapper.properties");
    if maven_props.is_file() {
        if let Ok(text) = fs::read_to_string(&maven_props) {
            for line in text.lines() {
                let line = line.trim();
                if let Some(url) = line.strip_prefix("distributionUrl=") {
                    if let Some(pos) = url.find("apache-maven-") {
                        let rest = &url[pos + 13..];
                        let version: String = rest
                            .chars()
                            .take_while(|c| c.is_ascii_digit() || *c == '.')
                            .collect();
                        if !version.is_empty() {
                            maven_ver = Some(version.clone());
                            if hint.is_none() {
                                hint = Some(format!("mvnw {version}"));
                            }
                            break;
                        }
                    }
                }
            }
        }
        if hint.is_none() {
            hint = Some("mvnw".into());
        }
    }
    (hint, maven_ver, gradle_ver)
}

pub fn list_projects_to_pretty_json(items: &[ProjectListItem]) -> Result<String> {
    Ok(serde_json::to_string_pretty(items)?)
}

/// Detect drift between each bound project's local binding and its repository metadata.
pub fn project_drifts(items: &[ProjectListItem], config: &Config) -> Vec<(PathBuf, Vec<String>)> {
    let mut drifts = Vec::new();
    for item in items {
        let mut reasons = Vec::new();
        if !item.directory_exists {
            reasons.push("missing_directory".into());
        }
        if let Some(status) = item.recommendation_status {
            match status {
                ProjectStatus::Mismatch => reasons.push("jdk_mismatch".into()),
                ProjectStatus::MissingJdk => reasons.push("jdk_missing".into()),
                ProjectStatus::Matched => {}
            }
        }
        if let Some(inspection) = &item.inspection {
            if let Some(declared) = &inspection.declared_maven {
                let bound = item
                    .binding
                    .maven_id
                    .as_deref()
                    .and_then(|id| config.mavens.iter().find(|m| m.id == id))
                    .map(|m| (m.id.as_str(), m.version.as_str()));
                if !bound.is_some_and(|(id, ver)| id == declared || ver == declared) {
                    reasons.push(format!("maven_drift:{declared}"));
                }
            }
            if let Some(declared) = &inspection.declared_gradle {
                let bound = item
                    .binding
                    .gradle_id
                    .as_deref()
                    .and_then(|id| config.gradles.iter().find(|g| g.id == id))
                    .map(|g| (g.id.as_str(), g.version.as_str()));
                if !bound.is_some_and(|(id, ver)| id == declared || ver == declared) {
                    reasons.push(format!("gradle_drift:{declared}"));
                }
            }
        }
        if !reasons.is_empty() {
            drifts.push((item.binding.path.clone(), reasons));
        }
    }
    drifts
}

pub fn list_projects(store: &ConfigStore) -> Result<Vec<ProjectListItem>> {
    let config = store.load()?;
    Ok(config
        .projects
        .iter()
        .map(|project| {
            let directory_exists = project.path.is_dir();
            let inspection = inspect_project(&project.path).ok();
            let bound_jdk = config
                .jdks
                .iter()
                .find(|jdk| jdk.id == project.jdk_id)
                .cloned();
            let recommendation_status = if bound_jdk.is_none() {
                Some(ProjectStatus::MissingJdk)
            } else {
                inspection.as_ref().and_then(|inspection| {
                    inspection.recommended_major.map(|recommended| {
                        if bound_jdk.as_ref().map(|jdk| jdk.major_version) == Some(recommended) {
                            ProjectStatus::Matched
                        } else {
                            ProjectStatus::Mismatch
                        }
                    })
                })
            };
            ProjectListItem {
                binding: project.clone(),
                inspection,
                directory_exists,
                bound_jdk,
                recommendation_status,
            }
        })
        .collect())
}

fn write_jdk_version_file(store: &ConfigStore, project: &Path, selector: &str) -> Result<()> {
    if project.join(".jdeck.json").exists() {
        return Err(Error::Invalid(
            "Refusing to add .java-version above an existing .jdeck.json".into(),
        ));
    }
    let destination = project.join(".java-version");
    let contents = format!("{selector}\n");
    if destination.exists() {
        if !destination.is_file() {
            return Err(Error::Invalid(
                "Refusing to replace a non-file .java-version".into(),
            ));
        }
        let current = fs::read_to_string(&destination)?;
        if first_nonempty_line(&current) == Some(selector) {
            return Ok(());
        }
        return Err(Error::Invalid(format!(
            "Existing .java-version was preserved; review its contents before overwriting: {}",
            destination.display()
        )));
    }
    fs::create_dir_all(store.home().join("backups"))?;
    let mut temporary = tempfile::NamedTempFile::new_in(project)?;
    use std::io::Write;
    temporary.write_all(contents.as_bytes())?;
    temporary.as_file().sync_all()?;
    if let Err(error) = temporary.persist_noclobber(&destination) {
        return Err(Error::Io(error.error));
    }
    Ok(())
}

pub fn bind_project(
    store: &ConfigStore,
    path: impl AsRef<Path>,
    jdk_id: &str,
    write_version_file: bool,
) -> Result<Config> {
    let path = checked_directory(path.as_ref())?;
    let config = store.load()?;
    let jdk = config
        .jdks
        .iter()
        .find(|jdk| jdk.id == jdk_id)
        .ok_or_else(|| Error::Invalid(format!("Unknown JDK ID: {jdk_id}")))?;
    if !jdk.path.is_dir() {
        return Err(Error::Invalid(format!(
            "JDK directory is missing: {}",
            jdk.path.display()
        )));
    }
    let previous = config
        .projects
        .iter()
        .find(|project| same_path(&project.path, &path))
        .cloned();
    store.update(|config| {
        config
            .projects
            .retain(|project| !same_path(&project.path, &path));
        config.projects.push(Project {
            path: path.clone(),
            jdk_id: jdk_id.into(),
            maven_id: previous
                .as_ref()
                .and_then(|project| project.maven_id.clone()),
            gradle_id: previous
                .as_ref()
                .and_then(|project| project.gradle_id.clone()),
            tag: previous.as_ref().and_then(|project| project.tag.clone()),
        });
        config.projects.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(())
    })?;
    if write_version_file {
        if let Err(error) = write_jdk_version_file(store, &path, &jdk.major_version.to_string()) {
            let rollback = store.update(|config| {
                config
                    .projects
                    .retain(|project| !same_path(&project.path, &path));
                if let Some(previous) = &previous {
                    config.projects.push(previous.clone());
                    config.projects.sort_by(|a, b| a.path.cmp(&b.path));
                }
                Ok(())
            });
            if let Err(rollback) = rollback {
                return Err(Error::Invalid(format!(
                    "Project binding file failed: {error}; rollback failed: {rollback}"
                )));
            }
            return Err(error);
        }
    }
    store.load()
}

/// Bind or clear the optional project-level Maven override for an already bound project.
pub fn bind_project_maven(
    store: &ConfigStore,
    path: impl AsRef<Path>,
    maven_id: Option<&str>,
) -> Result<Config> {
    let path = checked_directory(path.as_ref())?;
    let config = store.load()?;
    if let Some(id) = maven_id {
        let maven = config
            .mavens
            .iter()
            .find(|maven| maven.id == id)
            .ok_or_else(|| Error::Invalid(format!("Unknown Maven ID: {id}")))?;
        if !maven.path.is_dir() {
            return Err(Error::Invalid(format!(
                "Maven directory is missing: {}",
                maven.path.display()
            )));
        }
    }
    store.update(|config| {
        let project = config
            .projects
            .iter_mut()
            .find(|project| same_path(&project.path, &path))
            .ok_or_else(|| Error::Invalid("Bind a JDK to this project first".into()))?;
        project.maven_id = maven_id.map(ToOwned::to_owned);
        Ok(())
    })
}

/// Bind or clear the optional project-level Gradle override for an already bound project.
pub fn bind_project_gradle(
    store: &ConfigStore,
    path: impl AsRef<Path>,
    gradle_id: Option<&str>,
) -> Result<Config> {
    let path = checked_directory(path.as_ref())?;
    let config = store.load()?;
    if let Some(id) = gradle_id {
        let gradle = config
            .gradles
            .iter()
            .find(|gradle| gradle.id == id)
            .ok_or_else(|| Error::Invalid(format!("Unknown Gradle ID: {id}")))?;
        if !gradle.path.is_dir() {
            return Err(Error::Invalid(format!(
                "Gradle directory is missing: {}",
                gradle.path.display()
            )));
        }
    }
    store.update(|config| {
        let project = config
            .projects
            .iter_mut()
            .find(|project| same_path(&project.path, &path))
            .ok_or_else(|| Error::Invalid("Bind a JDK to this project first".into()))?;
        project.gradle_id = gradle_id.map(ToOwned::to_owned);
        Ok(())
    })
}

/// Set or clear the optional grouping tag for an already bound project.
pub fn bind_project_tag(
    store: &ConfigStore,
    path: impl AsRef<Path>,
    tag: Option<&str>,
) -> Result<Config> {
    let path = checked_directory(path.as_ref())?;
    let normalized = tag
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    store.update(|config| {
        let project = config
            .projects
            .iter_mut()
            .find(|project| same_path(&project.path, &path))
            .ok_or_else(|| Error::Invalid("Bind a JDK to this project first".into()))?;
        project.tag = normalized;
        Ok(())
    })
}

pub fn unbind_project(
    store: &ConfigStore,
    path: impl AsRef<Path>,
    remove_version_file: bool,
) -> Result<Config> {
    let requested = path.as_ref();
    if !requested.is_absolute() {
        return Err(Error::Invalid("Project path must be absolute".into()));
    }
    let path = if requested.exists() {
        checked_directory(requested)?
    } else {
        requested.to_path_buf()
    };
    let config = store.load()?;
    let expected = config
        .projects
        .iter()
        .find(|project| same_path(&project.path, &path))
        .and_then(|project| config.jdks.iter().find(|jdk| jdk.id == project.jdk_id))
        .map(|jdk| jdk.major_version.to_string());
    unbind_with_update(store, &path, expected, remove_version_file, || {
        store.update(|config| {
            config
                .projects
                .retain(|project| !same_path(&project.path, &path));
            Ok(())
        })
    })
}

fn unbind_with_update(
    store: &ConfigStore,
    path: &Path,
    expected: Option<String>,
    remove_version_file: bool,
    update: impl FnOnce() -> Result<Config>,
) -> Result<Config> {
    let mut removed = None;
    if remove_version_file && path.is_dir() {
        let destination = path.join(".java-version");
        if destination.is_file() {
            let text = fs::read_to_string(&destination)?;
            if expected
                .as_deref()
                .is_some_and(|expected| first_nonempty_line(&text) == Some(expected))
            {
                let backup_dir = store.home().join("backups");
                fs::create_dir_all(&backup_dir)?;
                let stamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|error| Error::Invalid(error.to_string()))?
                    .as_nanos();
                fs::copy(
                    &destination,
                    backup_dir.join(format!("java-version-{}-{stamp}", std::process::id())),
                )?;
                let original = fs::read(&destination)?;
                fs::remove_file(&destination)?;
                removed = Some((destination, original));
            }
        }
    }
    match update() {
        Ok(config) => Ok(config),
        Err(error) => {
            let Some((destination, original)) = removed else {
                return Err(error);
            };
            let restore = (|| -> Result<()> {
                if destination.exists() {
                    return Err(Error::Invalid(
                        "Refusing to overwrite a .java-version recreated during rollback".into(),
                    ));
                }
                let mut temporary = tempfile::Builder::new()
                    .prefix(".jdeck-version-rollback-")
                    .tempfile_in(path)?;
                temporary.write_all(&original)?;
                temporary
                    .persist_noclobber(&destination)
                    .map_err(|error| Error::Io(error.error))?;
                Ok(())
            })();
            match restore {
                Ok(()) => Err(error),
                Err(restore) => Err(Error::Invalid(format!(
                    "Project unbind failed: {error}; .java-version rollback failed: {restore}"
                ))),
            }
        }
    }
}

/// Write a repository-level `.jdeck.json` declaring optional JDK, Maven, and
/// Gradle versions. Refuses to overwrite an existing file unless `force` is true.
pub fn write_jdeck_json(
    directory: &Path,
    java_version: Option<&str>,
    maven_version: Option<&str>,
    gradle_version: Option<&str>,
    force: bool,
) -> Result<PathBuf> {
    let dir = checked_directory(directory)?;
    if java_version.is_none() && maven_version.is_none() && gradle_version.is_none() {
        return Err(Error::Invalid(
            "Provide at least one of java_version, maven_version or gradle_version".into(),
        ));
    }
    let target = dir.join(".jdeck.json");
    if target.exists() && !force {
        return Err(Error::Invalid(format!(
            "{} already exists; pass --force to overwrite",
            target.display()
        )));
    }
    let mut map = serde_json::Map::new();
    if let Some(value) = java_version.map(str::trim).filter(|v| !v.is_empty()) {
        map.insert(
            "java_version".into(),
            serde_json::Value::String(value.into()),
        );
    }
    if let Some(value) = maven_version.map(str::trim).filter(|v| !v.is_empty()) {
        map.insert(
            "maven_version".into(),
            serde_json::Value::String(value.into()),
        );
    }
    if let Some(value) = gradle_version.map(str::trim).filter(|v| !v.is_empty()) {
        map.insert(
            "gradle_version".into(),
            serde_json::Value::String(value.into()),
        );
    }
    let mut content = serde_json::to_string_pretty(&serde_json::Value::Object(map))?;
    content.push('\n');
    let mut file = fs::File::create(&target)?;
    file.write_all(content.as_bytes())?;
    file.sync_all()?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Jdk, JdkSource};

    fn fixture() -> (tempfile::TempDir, ConfigStore, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let jdk = temp.path().join("jdk");
        fs::create_dir(&jdk).unwrap();
        store
            .update(|config| {
                config.jdks.push(Jdk {
                    id: "jdk-11".into(),
                    name: "Fixture".into(),
                    version: "11.0.2".into(),
                    major_version: 11,
                    vendor: "fixture".into(),
                    arch: "x86_64".into(),
                    path: jdk.clone(),
                    source: JdkSource::Imported,
                    size_bytes: 0,
                    alias: None,
                    note: None,
                });
                Ok(())
            })
            .unwrap();
        (temp, store, jdk)
    }

    #[test]
    fn inspects_maven_gradle_and_explicit_files_with_normalization() {
        let (temp, _, _) = fixture();
        let maven = temp.path().join("maven");
        fs::create_dir(&maven).unwrap();
        fs::write(
            maven.join("pom.xml"),
            "<project><properties><maven.compiler.source>1.8</maven.compiler.source></properties></project>",
        )
        .unwrap();
        assert_eq!(inspect_project(&maven).unwrap().recommended_major, Some(8));
        fs::write(
            maven.join("pom.xml"),
            "<project><properties><java.version>21</java.version></properties><build><plugins><plugin><configuration><release>${java.version}</release></configuration></plugin></plugins></build></project>",
        )
        .unwrap();
        assert_eq!(inspect_project(&maven).unwrap().recommended_major, Some(21));
        let gradle = temp.path().join("gradle");
        fs::create_dir(&gradle).unwrap();
        fs::write(
            gradle.join("build.gradle.kts"),
            "java { toolchain { languageVersion.set(JavaLanguageVersion.of(17)) } }",
        )
        .unwrap();
        let inspection = inspect_project(&gradle).unwrap();
        assert_eq!(inspection.recommended_major, Some(17));
        assert_eq!(inspection.build_system, "gradle");
        fs::write(gradle.join(".java-version"), "11 # local override\n").unwrap();
        let inspection = inspect_project(&gradle).unwrap();
        assert_eq!(inspection.recommended_major, Some(17));
        assert_eq!(
            inspection.existing_version_file.as_deref().map(Path::new),
            Some(inspection.path.join(".java-version").as_path())
        );
        let local = temp.path().join("local");
        fs::create_dir(&local).unwrap();
        fs::write(local.join(".java-version"), "1.8\n").unwrap();
        assert_eq!(inspect_project(&local).unwrap().recommended_major, Some(8));
        fs::write(
            gradle.join("build.gradle.kts"),
            "sourceCompatibility = JavaVersion.VERSION_1_8",
        )
        .unwrap();
        assert_eq!(inspect_project(&gradle).unwrap().recommended_major, Some(8));
    }

    #[test]
    fn mixed_build_projects_use_maven_for_both_label_and_recommendation() {
        let (temp, _, _) = fixture();
        let project = temp.path().join("mixed");
        fs::create_dir(&project).unwrap();
        fs::write(
            project.join("pom.xml"),
            "<project><properties><maven.compiler.release>11</maven.compiler.release></properties></project>",
        )
        .unwrap();
        fs::write(
            project.join("build.gradle"),
            "sourceCompatibility = JavaVersion.VERSION_21",
        )
        .unwrap();
        let inspection = inspect_project(&project).unwrap();
        assert_eq!(inspection.build_system, "maven");
        assert_eq!(inspection.recommended_major, Some(11));
        assert_eq!(
            inspection.recommendation_source.as_deref(),
            Some("pom.xml · maven.compiler.release")
        );
    }

    #[test]
    fn binding_is_absolute_idempotent_and_protects_existing_version_files() {
        let (temp, store, _) = fixture();
        let project = temp.path().join("project");
        fs::create_dir(&project).unwrap();
        let config = bind_project(&store, &project, "jdk-11", false).unwrap();
        assert_eq!(config.projects.len(), 1);
        assert!(!project.join(".java-version").exists());
        let config = bind_project(&store, &project, "jdk-11", false).unwrap();
        assert_eq!(config.projects.len(), 1);
        fs::write(project.join(".java-version"), "8\n").unwrap();
        assert!(bind_project(&store, &project, "jdk-11", true).is_err());
        assert_eq!(
            fs::read_to_string(project.join(".java-version")).unwrap(),
            "8\n"
        );
        assert_eq!(store.load().unwrap().projects, config.projects);
        fs::remove_file(project.join(".java-version")).unwrap();
        bind_project(&store, &project, "jdk-11", true).unwrap();
        assert_eq!(
            fs::read_to_string(project.join(".java-version")).unwrap(),
            "11\n"
        );
        assert!(store
            .home()
            .join("backups")
            .read_dir()
            .unwrap()
            .next()
            .is_none());
        fs::write(project.join(".java-version"), "user-edit\n").unwrap();
        unbind_project(&store, &project, true).unwrap();
        assert_eq!(
            fs::read_to_string(project.join(".java-version")).unwrap(),
            "user-edit\n"
        );
        assert!(store.load().unwrap().projects.is_empty());
        assert!(bind_project(&store, Path::new("relative"), "jdk-11", false).is_err());
    }

    #[test]
    fn unbind_restores_a_deleted_version_file_when_config_commit_fails() {
        let (temp, store, _) = fixture();
        let project = temp.path().join("project");
        fs::create_dir(&project).unwrap();
        bind_project(&store, &project, "jdk-11", true).unwrap();
        let error = unbind_with_update(&store, &project, Some("11".into()), true, || {
            Err(Error::Invalid("injected config failure".into()))
        })
        .unwrap_err();
        assert!(error.to_string().contains("injected config failure"));
        assert_eq!(
            fs::read_to_string(project.join(".java-version")).unwrap(),
            "11\n"
        );
        assert_eq!(store.load().unwrap().projects.len(), 1);
    }

    #[test]
    fn unbind_removes_only_the_matching_managed_version_file() {
        let (temp, store, _) = fixture();
        let project = temp.path().join("project");
        fs::create_dir(&project).unwrap();
        bind_project(&store, &project, "jdk-11", true).unwrap();
        unbind_project(&store, &project, true).unwrap();
        assert!(!project.join(".java-version").exists());
        assert_eq!(store.home().join("backups").read_dir().unwrap().count(), 1);
    }

    #[test]
    fn missing_jdk_status_serializes_in_snake_case_and_rebind_preserves_maven() {
        assert_eq!(
            serde_json::to_string(&ProjectStatus::MissingJdk).unwrap(),
            "\"missing_jdk\""
        );
        let (temp, store, _) = fixture();
        let maven_dir = temp.path().join("maven-3.9.9");
        fs::create_dir(&maven_dir).unwrap();
        store
            .update(|config| {
                config.mavens.push(crate::model::MavenInstall {
                    id: "maven-3.9.9".into(),
                    name: "Apache Maven 3.9.9".into(),
                    version: "3.9.9".into(),
                    path: maven_dir.clone(),
                    source: crate::model::MavenSource::Managed,
                    size_bytes: 0,
                    alias: None,
                    note: None,
                });
                Ok(())
            })
            .unwrap();
        let project = temp.path().join("project");
        fs::create_dir(&project).unwrap();
        bind_project(&store, &project, "jdk-11", false).unwrap();
        let bound = bind_project_maven(&store, &project, Some("maven-3.9.9")).unwrap();
        assert_eq!(bound.projects[0].maven_id.as_deref(), Some("maven-3.9.9"));
        // Re-binding the JDK must preserve the existing Maven binding.
        let rebound = bind_project(&store, &project, "jdk-11", false).unwrap();
        assert_eq!(rebound.projects[0].maven_id.as_deref(), Some("maven-3.9.9"));
        // Clearing the Maven binding returns it to global fallback.
        let cleared = bind_project_maven(&store, &project, None).unwrap();
        assert_eq!(cleared.projects[0].maven_id, None);
    }

    #[test]
    fn wrapper_hint_is_detected_for_gradle_and_maven_projects() {
        let (temp, _, _) = fixture();
        let gradle_proj = temp.path().join("gproj");
        fs::create_dir_all(gradle_proj.join("gradle/wrapper")).unwrap();
        fs::write(
            gradle_proj.join("gradle/wrapper/gradle-wrapper.properties"),
            "distributionUrl=https\\://services.gradle.org/distributions/gradle-8.10.2-bin.zip\n",
        )
        .unwrap();
        assert_eq!(
            inspect_project(&gradle_proj)
                .unwrap()
                .wrapper_hint
                .as_deref(),
            Some("gradlew 8.10.2")
        );
    }

    #[test]
    fn project_tag_defaults_none_and_is_preserved_on_rebind() {
        let (temp, store, _) = fixture();
        let project = temp.path().join("tagged");
        fs::create_dir(&project).unwrap();
        let bound = bind_project(&store, &project, "jdk-11", false).unwrap();
        assert_eq!(bound.projects[0].tag, None);
        let tagged = bind_project_tag(&store, &project, Some("  work  ")).unwrap();
        assert_eq!(tagged.projects[0].tag.as_deref(), Some("work"));
        let rebound = bind_project(&store, &project, "jdk-11", false).unwrap();
        assert_eq!(rebound.projects[0].tag.as_deref(), Some("work"));
        let cleared = bind_project_tag(&store, &project, Some("   ")).unwrap();
        assert_eq!(cleared.projects[0].tag, None);
        // Older serialized Project JSON without `tag` still parses.
        let legacy = serde_json::json!({
            "path": project,
            "jdk_id": "jdk-11"
        });
        let parsed: Project = serde_json::from_value(legacy).unwrap();
        assert_eq!(parsed.tag, None);
    }
}
