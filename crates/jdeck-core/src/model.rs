use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JdkSource {
    Managed,
    Imported,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Jdk {
    pub id: String,
    pub name: String,
    pub version: String,
    pub major_version: u32,
    pub vendor: String,
    pub arch: String,
    pub path: PathBuf,
    pub source: JdkSource,
    pub size_bytes: u64,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

pub fn jdks_to_pretty_json(jdks: &[Jdk]) -> Result<String> {
    Ok(serde_json::to_string_pretty(jdks)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MavenSource {
    Managed,
    Imported,
}

/// A locally installed Maven distribution. `path` is never exported in an
/// environment snapshot; only version and active state are shared.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenInstall {
    pub id: String,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub source: MavenSource,
    pub size_bytes: u64,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GradleSource {
    Managed,
    Imported,
}

/// A locally installed Gradle distribution. `path` is never exported in an
/// environment snapshot; only version and active state are shared.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GradleInstall {
    pub id: String,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub source: GradleSource,
    pub size_bytes: u64,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ProxyConfig {
    pub enabled: bool,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub path: PathBuf,
    pub jdk_id: String,
    /// Optional project-level Maven binding. Older configs deserialize to `None`.
    #[serde(default)]
    pub maven_id: Option<String>,
    /// Optional project-level Gradle binding. Older configs deserialize to `None`.
    #[serde(default)]
    pub gradle_id: Option<String>,
    /// Optional user-defined grouping tag (e.g. "work", "oss", "legacy").
    #[serde(default)]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

/// Interface language. Stored in `config.json`; older configs without the field
/// deserialize to [`Language::System`] because the `Config` field carries
/// `#[serde(default)]`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum Language {
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "en-US")]
    EnUs,
}

impl Language {
    pub const ALL: [Self; 3] = [Self::System, Self::ZhCn, Self::EnUs];

    /// Concrete locale after resolving `System` against the host locale.
    pub fn resolved(self, system_locale: Option<&str>) -> ResolvedLanguage {
        match self {
            Self::ZhCn => ResolvedLanguage::ZhCn,
            Self::EnUs => ResolvedLanguage::EnUs,
            Self::System => match system_locale {
                Some(locale) if is_english_locale(locale) => ResolvedLanguage::EnUs,
                Some(locale) if is_chinese_locale(locale) => ResolvedLanguage::ZhCn,
                _ => Self::fallback_locale(),
            },
        }
    }

    /// Keep the pre-i18n behaviour: an undetectable host locale falls back to zh-CN.
    fn fallback_locale() -> ResolvedLanguage {
        ResolvedLanguage::ZhCn
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedLanguage {
    ZhCn,
    EnUs,
}

impl ResolvedLanguage {
    pub fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

fn is_english_locale(locale: &str) -> bool {
    locale
        .split(['-', '_'])
        .next()
        .is_some_and(|part| part.eq_ignore_ascii_case("en"))
}

fn is_chinese_locale(locale: &str) -> bool {
    locale
        .split(['-', '_'])
        .next()
        .is_some_and(|part| part.eq_ignore_ascii_case("zh"))
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Config {
    pub schema_version: u32,
    #[serde(default)]
    pub revision: u64,
    pub global_jdk_id: Option<String>,
    pub jdks_dir: PathBuf,
    #[serde(default)]
    pub sync_system_java_home: bool,
    #[serde(default)]
    pub proxy: ProxyConfig,
    #[serde(default)]
    pub jdks: Vec<Jdk>,
    /// Managed/imported Maven distributions. Deserializes to an empty list for
    /// every config written by v0.1–v0.3.
    #[serde(default)]
    pub mavens: Vec<MavenInstall>,
    #[serde(default)]
    pub active_maven_id: Option<String>,
    #[serde(default)]
    pub mavens_dir: Option<PathBuf>,
    /// Managed/imported Gradle distributions. Deserializes to an empty list for
    /// every config written by v0.1–v0.4.
    #[serde(default)]
    pub gradles: Vec<GradleInstall>,
    #[serde(default)]
    pub active_gradle_id: Option<String>,
    #[serde(default)]
    pub gradles_dir: Option<PathBuf>,
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub theme: Theme,
    #[serde(default)]
    pub language: Language,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub launch_at_login: bool,
    #[serde(default)]
    pub last_environment_backup: Option<PathBuf>,
    #[serde(default)]
    pub current_link_warning: Option<String>,
}

impl Config {
    pub fn parse(bytes: &[u8], home: &std::path::Path) -> Result<Self> {
        let mut config: Self = serde_json::from_slice(bytes)?;
        if config.jdks_dir == std::path::Path::new("~/.jdeck/jdks") {
            config.jdks_dir = home.join("jdks");
        }
        config.validate()?;
        Ok(config)
    }

    pub fn new(home: &std::path::Path) -> Self {
        Self {
            schema_version: 1,
            revision: 0,
            global_jdk_id: None,
            jdks_dir: home.join("jdks"),
            sync_system_java_home: false,
            proxy: ProxyConfig::default(),
            jdks: vec![],
            mavens: vec![],
            active_maven_id: None,
            mavens_dir: None,
            gradles: vec![],
            active_gradle_id: None,
            gradles_dir: None,
            projects: vec![],
            theme: Theme::System,
            language: Language::System,
            close_to_tray: true,
            launch_at_login: false,
            last_environment_backup: None,
            current_link_warning: None,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.schema_version != 1 {
            return Err(Error::Invalid(format!(
                "Unsupported config schema: {}",
                self.schema_version
            )));
        }
        if !self.jdks_dir.is_absolute() {
            return Err(Error::Invalid("jdks_dir must be an absolute path".into()));
        }
        let mut ids = HashSet::new();
        let mut paths = HashSet::new();
        for jdk in &self.jdks {
            if jdk.id.is_empty()
                || !ids.insert(jdk.id.clone())
                || !paths.insert(platform_path_key(&jdk.path))
            {
                return Err(Error::Invalid(
                    "Empty/duplicate JDK ID or duplicate path".into(),
                ));
            }
            if !jdk.path.is_absolute() || jdk.major_version == 0 {
                return Err(Error::Invalid(
                    "JDK requires an absolute path and a valid version".into(),
                ));
            }
        }
        if self
            .global_jdk_id
            .as_ref()
            .is_some_and(|id| !ids.contains(id))
        {
            return Err(Error::Invalid(
                "global_jdk_id references an unknown JDK".into(),
            ));
        }
        let mut maven_ids = HashSet::new();
        let mut maven_paths = HashSet::new();
        for maven in &self.mavens {
            if maven.id.is_empty()
                || !maven_ids.insert(maven.id.clone())
                || !maven_paths.insert(platform_path_key(&maven.path))
            {
                return Err(Error::Invalid(
                    "Empty/duplicate Maven ID or duplicate path".into(),
                ));
            }
            if !maven.path.is_absolute() || maven.version.is_empty() {
                return Err(Error::Invalid(
                    "Maven requires an absolute path and a version".into(),
                ));
            }
        }
        if self
            .active_maven_id
            .as_ref()
            .is_some_and(|id| !maven_ids.contains(id))
        {
            return Err(Error::Invalid(
                "active_maven_id references an unknown Maven".into(),
            ));
        }
        if let Some(directory) = &self.mavens_dir {
            if !directory.is_absolute() {
                return Err(Error::Invalid("mavens_dir must be an absolute path".into()));
            }
        }
        let mut gradle_ids = HashSet::new();
        let mut gradle_paths = HashSet::new();
        for gradle in &self.gradles {
            if gradle.id.is_empty()
                || !gradle_ids.insert(gradle.id.clone())
                || !gradle_paths.insert(platform_path_key(&gradle.path))
            {
                return Err(Error::Invalid(
                    "Empty/duplicate Gradle ID or duplicate path".into(),
                ));
            }
            if !gradle.path.is_absolute() || gradle.version.is_empty() {
                return Err(Error::Invalid(
                    "Gradle requires an absolute path and a version".into(),
                ));
            }
        }
        if self
            .active_gradle_id
            .as_ref()
            .is_some_and(|id| !gradle_ids.contains(id))
        {
            return Err(Error::Invalid(
                "active_gradle_id references an unknown Gradle".into(),
            ));
        }
        if let Some(directory) = &self.gradles_dir {
            if !directory.is_absolute() {
                return Err(Error::Invalid(
                    "gradles_dir must be an absolute path".into(),
                ));
            }
        }
        for project in &self.projects {
            if !project.path.is_absolute() || !ids.contains(&project.jdk_id) {
                return Err(Error::Invalid(
                    "Project binding has an invalid path or JDK ID".into(),
                ));
            }
            if project
                .maven_id
                .as_ref()
                .is_some_and(|id| !maven_ids.contains(id))
            {
                return Err(Error::Invalid(
                    "Project binding references an unknown Maven".into(),
                ));
            }
            if project
                .gradle_id
                .as_ref()
                .is_some_and(|id| !gradle_ids.contains(id))
            {
                return Err(Error::Invalid(
                    "Project binding references an unknown Gradle".into(),
                ));
            }
        }
        Ok(())
    }
}

pub(crate) fn platform_path_key(path: &std::path::Path) -> String {
    let value = path.to_string_lossy().into_owned();
    #[cfg(target_os = "windows")]
    {
        if let Some(unc) = value.strip_prefix(r"\\?\UNC\") {
            format!(r"\\{unc}").to_lowercase()
        } else {
            value.trim_start_matches(r"\\?\").to_lowercase()
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy_folder() -> std::path::PathBuf {
        std::env::temp_dir()
            .join("jdeck-language-tests")
            .join("jdks")
    }

    #[test]
    fn configs_written_before_i18n_still_parse_as_system_language() {
        let legacy = serde_json::json!({
            "schema_version": 1,
            "revision": 7,
            "global_jdk_id": null,
            "jdks_dir": legacy_folder(),
            "sync_system_java_home": false,
            "proxy": { "enabled": false, "url": "" },
            "jdks": [],
            "projects": [],
            "theme": "dark",
            "close_to_tray": true,
            "launch_at_login": false,
        });
        let bytes = serde_json::to_vec(&legacy).unwrap();
        let config = Config::parse(&bytes, &std::env::temp_dir()).unwrap();
        assert_eq!(config.language, Language::System);
        assert_eq!(config.schema_version, 1);
        assert_eq!(config.theme, Theme::Dark);
        assert_eq!(config.revision, 7);
    }

    #[test]
    fn every_language_serializes_to_its_documented_code_and_round_trips() {
        let home = std::env::temp_dir();
        let mut config = Config::new(&home);
        for (language, code) in [
            (Language::System, "\"system\""),
            (Language::ZhCn, "\"zh-CN\""),
            (Language::EnUs, "\"en-US\""),
        ] {
            config.language = language;
            let bytes = serde_json::to_vec(&config).unwrap();
            let text = String::from_utf8(bytes.clone()).unwrap();
            assert!(
                text.contains(&format!("\"language\":{code}")),
                "missing {code} in {text}"
            );
            assert_eq!(Config::parse(&bytes, &home).unwrap().language, language);
        }
        assert_eq!(Config::new(&home).language, Language::System);
    }

    #[test]
    fn system_language_resolves_against_the_host_locale_and_falls_back_to_chinese() {
        assert_eq!(
            Language::System.resolved(Some("en-US")),
            ResolvedLanguage::EnUs
        );
        assert_eq!(
            Language::System.resolved(Some("en_GB.UTF-8")),
            ResolvedLanguage::EnUs
        );
        assert_eq!(
            Language::System.resolved(Some("zh-CN")),
            ResolvedLanguage::ZhCn
        );
        assert_eq!(
            Language::System.resolved(Some("zh-Hans-CN")),
            ResolvedLanguage::ZhCn
        );
        assert_eq!(
            Language::System.resolved(Some("de-DE")),
            ResolvedLanguage::ZhCn
        );
        assert_eq!(Language::System.resolved(None), ResolvedLanguage::ZhCn);
        assert_eq!(Language::EnUs.resolved(Some("zh-CN")).code(), "en-US");
        assert_eq!(Language::ZhCn.resolved(Some("en-US")).code(), "zh-CN");
    }

    #[test]
    fn configs_written_before_maven_support_still_parse() {
        let home = std::env::temp_dir();
        let legacy = serde_json::json!({
            "schema_version": 1,
            "revision": 2,
            "global_jdk_id": null,
            "jdks_dir": legacy_folder(),
            "projects": [{ "path": legacy_folder(), "jdk_id": "missing-for-parse" }],
            "theme": "system",
            "close_to_tray": true
        });
        // Unknown ID makes validate fail; strip projects to test only serde defaults.
        let mut legacy = legacy;
        legacy.as_object_mut().unwrap().remove("projects");
        let bytes = serde_json::to_vec(&legacy).unwrap();
        let config = Config::parse(&bytes, &home).unwrap();
        assert!(config.mavens.is_empty());
        assert!(config.active_maven_id.is_none());
        assert!(config.mavens_dir.is_none());
        assert_eq!(config.schema_version, 1);
    }

    #[test]
    fn maven_fields_round_trip_and_references_are_validated() {
        let home = std::env::temp_dir();
        let mut config = Config::new(&home);
        let maven = MavenInstall {
            id: "maven-3.9.9".into(),
            name: "Apache Maven 3.9.9".into(),
            version: "3.9.9".into(),
            path: home.join("mavens").join("apache-maven-3.9.9"),
            source: MavenSource::Managed,
            size_bytes: 9_000_000,
            alias: None,
            note: None,
        };
        let binding = Project {
            path: home.join("repo"),
            jdk_id: "jdk".into(),
            maven_id: Some(maven.id.clone()),
            gradle_id: None,
            tag: None,
        };
        config.jdks.push(Jdk {
            id: "jdk".into(),
            name: "JDK".into(),
            version: "21".into(),
            major_version: 21,
            vendor: "test".into(),
            arch: "x86_64".into(),
            path: home.join("jdk"),
            source: JdkSource::Managed,
            size_bytes: 0,
            alias: None,
            note: None,
        });
        config.mavens.push(maven);
        config.active_maven_id = Some("maven-3.9.9".into());
        config.mavens_dir = Some(home.join("mavens"));
        config.projects.push(binding);
        config.validate().unwrap();
        let bytes = serde_json::to_vec(&config).unwrap();
        let restored = Config::parse(&bytes, &home).unwrap();
        assert_eq!(restored.mavens.len(), 1);
        assert_eq!(
            restored.projects[0].maven_id.as_deref(),
            Some("maven-3.9.9")
        );
        let mut broken = restored.clone();
        broken.active_maven_id = Some("missing".into());
        assert!(broken.validate().is_err());
        broken.active_maven_id = None;
        broken.projects[0].maven_id = Some("missing".into());
        assert!(broken.validate().is_err());
    }
}
