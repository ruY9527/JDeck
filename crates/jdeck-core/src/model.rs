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
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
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
    #[serde(default)]
    pub projects: Vec<Project>,
    #[serde(default)]
    pub theme: Theme,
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
            projects: vec![],
            theme: Theme::System,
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
        for project in &self.projects {
            if !project.path.is_absolute() || !ids.contains(&project.jdk_id) {
                return Err(Error::Invalid(
                    "Project binding has an invalid path or JDK ID".into(),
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
