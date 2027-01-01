//! Sanitized environment snapshots for moving JDeck between machines.
//!
//! The exported JSON is a strict allow-list of non-identifying preferences:
//! no local paths, user names, proxy credentials or machine-specific IDs ever
//! leave this module's `Snapshot` type.

use crate::{
    config::ConfigStore,
    gradle::{self, GradleStatus},
    management::{self, Settings},
    maven::{self, MirrorPreset},
    model::{Config, Language, Theme},
    Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotJdk {
    pub major_version: u32,
    pub vendor: String,
    pub version: String,
    pub arch: String,
    pub is_global: bool,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotMaven {
    pub version: String,
    pub is_active: bool,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotGradle {
    pub version: String,
    pub is_active: bool,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotMirrors {
    pub maven_preset: String,
    pub gradle_preset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SnapshotPreferences {
    pub theme: String,
    pub language: String,
    pub close_to_tray: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CliStatusDisk {
    pub jdk: u64,
    pub maven: u64,
    pub gradle: u64,
    pub maven_stale: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct CliStatus {
    pub jdk: String,
    pub maven: String,
    pub maven_mirror: String,
    pub gradle: String,
    pub gradle_mirror: String,
    pub terminal: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_bytes: Option<CliStatusDisk>,
}

pub fn cli_status_to_pretty_json(status: &CliStatus) -> Result<String> {
    Ok(serde_json::to_string_pretty(status)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    pub schema_version: u32,
    pub exported_at: String,
    pub jdeck_version: String,
    pub jdks: Vec<SnapshotJdk>,
    pub mavens: Vec<SnapshotMaven>,
    #[serde(default)]
    pub gradles: Vec<SnapshotGradle>,
    pub mirrors: SnapshotMirrors,
    pub preferences: SnapshotPreferences,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PreviewStatus {
    Ready,
    Missing,
    Pending,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PreviewItem {
    pub kind: String,
    pub key: String,
    pub label: String,
    pub status: PreviewStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotPreview {
    pub items: Vec<PreviewItem>,
    pub missing_jdks: Vec<SnapshotJdk>,
    pub missing_mavens: Vec<SnapshotMaven>,
    #[serde(default)]
    pub missing_gradles: Vec<SnapshotGradle>,
    pub download_majors: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApplyOptions {
    #[serde(default, alias = "applyMirrors")]
    pub apply_mirrors: bool,
    #[serde(default, alias = "applyPreferences")]
    pub apply_preferences: bool,
    #[serde(default, alias = "activateMatching")]
    pub activate_matching: bool,
    #[serde(default, alias = "applyMetadata")]
    pub apply_metadata: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ApplyResult {
    pub applied: Vec<String>,
    pub skipped: Vec<String>,
    pub config: Config,
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    // Howard Hinnant's civil calendar algorithm (UTC, no time crate needed).
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month as u32, day as u32)
}

fn timestamp() -> Result<String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Invalid(error.to_string()))?
        .as_secs();
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    let within = seconds % 86_400;
    Ok(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        within / 3600,
        (within % 3600) / 60,
        within % 60
    ))
}

fn preset_name(preset: MirrorPreset) -> &'static str {
    match preset {
        MirrorPreset::Official => "official",
        MirrorPreset::Aliyun => "aliyun",
        MirrorPreset::Tencent => "tencent",
        MirrorPreset::Huawei => "huawei",
        MirrorPreset::Custom => "custom",
    }
}

fn parse_preset(value: &str) -> Option<MirrorPreset> {
    match value {
        "official" => Some(MirrorPreset::Official),
        "aliyun" => Some(MirrorPreset::Aliyun),
        "tencent" => Some(MirrorPreset::Tencent),
        "huawei" => Some(MirrorPreset::Huawei),
        "custom" => Some(MirrorPreset::Custom),
        _ => None,
    }
}

fn theme_name(theme: Theme) -> &'static str {
    match theme {
        Theme::System => "system",
        Theme::Light => "light",
        Theme::Dark => "dark",
    }
}

fn parse_theme(value: &str) -> Option<Theme> {
    match value {
        "system" => Some(Theme::System),
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

fn language_name(language: Language) -> &'static str {
    match language {
        Language::System => "system",
        Language::ZhCn => "zh-CN",
        Language::EnUs => "en-US",
    }
}

fn parse_language(value: &str) -> Option<Language> {
    match value {
        "system" => Some(Language::System),
        "zh-CN" => Some(Language::ZhCn),
        "en-US" => Some(Language::EnUs),
        _ => None,
    }
}

fn mirror_presets(store: &ConfigStore, profile: &Path) -> Result<(MirrorPreset, MirrorPreset)> {
    let maven: maven::MavenStatus = maven::inspect_maven(profile)?;
    let gradle: GradleStatus = gradle::inspect_gradle(profile, store)?;
    Ok((maven.preset, gradle.preset))
}

/// Build a shareable snapshot from allow-listed fields only.
pub fn export_snapshot(store: &ConfigStore, profile: &Path) -> Result<Snapshot> {
    let config = store.load()?;
    let (maven_preset, gradle_preset) =
        mirror_presets(store, profile).unwrap_or((MirrorPreset::Official, MirrorPreset::Official));
    Ok(Snapshot {
        schema_version: 1,
        exported_at: timestamp()?,
        jdeck_version: env!("CARGO_PKG_VERSION").into(),
        jdks: config
            .jdks
            .iter()
            .map(|jdk| SnapshotJdk {
                major_version: jdk.major_version,
                vendor: jdk.vendor.clone(),
                version: jdk.version.clone(),
                arch: jdk.arch.clone(),
                is_global: config.global_jdk_id.as_deref() == Some(jdk.id.as_str()),
                alias: jdk.alias.clone(),
                note: jdk.note.clone(),
            })
            .collect(),
        mavens: config
            .mavens
            .iter()
            .map(|maven| SnapshotMaven {
                version: maven.version.clone(),
                is_active: config.active_maven_id.as_deref() == Some(maven.id.as_str()),
                alias: maven.alias.clone(),
                note: maven.note.clone(),
            })
            .collect(),
        gradles: config
            .gradles
            .iter()
            .map(|gradle| SnapshotGradle {
                version: gradle.version.clone(),
                is_active: config.active_gradle_id.as_deref() == Some(gradle.id.as_str()),
                alias: gradle.alias.clone(),
                note: gradle.note.clone(),
            })
            .collect(),
        mirrors: SnapshotMirrors {
            maven_preset: preset_name(maven_preset).into(),
            gradle_preset: preset_name(gradle_preset).into(),
        },
        preferences: SnapshotPreferences {
            theme: theme_name(config.theme).into(),
            language: language_name(config.language).into(),
            close_to_tray: config.close_to_tray,
        },
    })
}

pub fn parse_snapshot(bytes: &[u8]) -> Result<Snapshot> {
    let snapshot: Snapshot = serde_json::from_slice(bytes)?;
    if snapshot.schema_version != 1 {
        return Err(Error::Invalid(format!(
            "Unsupported snapshot schema: {}",
            snapshot.schema_version
        )));
    }
    if parse_preset(&snapshot.mirrors.maven_preset).is_none()
        || parse_preset(&snapshot.mirrors.gradle_preset).is_none()
        || parse_theme(&snapshot.preferences.theme).is_none()
        || parse_language(&snapshot.preferences.language).is_none()
    {
        return Err(Error::Invalid(
            "Snapshot contains an unknown preference".into(),
        ));
    }
    Ok(snapshot)
}

pub fn to_pretty_json(snapshot: &Snapshot) -> Result<String> {
    Ok(serde_json::to_string_pretty(snapshot)?)
}

fn item(
    kind: &str,
    key: impl Into<String>,
    label: impl Into<String>,
    status: PreviewStatus,
    detail: impl Into<String>,
) -> PreviewItem {
    PreviewItem {
        kind: kind.into(),
        key: key.into(),
        label: label.into(),
        status,
        detail: detail.into(),
    }
}

/// Compare an imported snapshot with the current machine, without writing.
pub fn preview_snapshot(
    store: &ConfigStore,
    profile: &Path,
    snapshot: &Snapshot,
) -> Result<SnapshotPreview> {
    let config = store.load()?;
    let (maven_preset, gradle_preset) =
        mirror_presets(store, profile).unwrap_or((MirrorPreset::Official, MirrorPreset::Official));
    let mut items = Vec::new();
    let mut missing_jdks = Vec::new();
    let mut missing_mavens = Vec::new();
    let mut missing_gradles = Vec::new();
    let mut download_majors = Vec::new();

    for expected in &snapshot.jdks {
        let key = format!(
            "jdk-{}-{}-{}",
            expected.major_version, expected.vendor, expected.version
        );
        let found = config.jdks.iter().any(|jdk| {
            jdk.major_version == expected.major_version
                && jdk.vendor == expected.vendor
                && jdk.version == expected.version
                && jdk.arch == expected.arch
        });
        items.push(item(
            "jdk",
            key,
            format!("Java {} · {}", expected.major_version, expected.vendor),
            if found {
                PreviewStatus::Ready
            } else {
                PreviewStatus::Missing
            },
            format!("{} / {}", expected.version, expected.arch),
        ));
        if !found {
            if !download_majors.contains(&expected.major_version) {
                download_majors.push(expected.major_version);
            }
            missing_jdks.push(expected.clone());
        }
    }
    for expected in &snapshot.mavens {
        let found = config
            .mavens
            .iter()
            .any(|maven| maven.version == expected.version);
        items.push(item(
            "maven",
            format!("maven-{}", expected.version),
            format!("Apache Maven {}", expected.version),
            if found {
                PreviewStatus::Ready
            } else {
                PreviewStatus::Missing
            },
            if found {
                "installed".to_string()
            } else {
                "not installed".to_string()
            },
        ));
        if !found {
            missing_mavens.push(expected.clone());
        }
    }
    for expected in &snapshot.gradles {
        let found = config
            .gradles
            .iter()
            .any(|gradle| gradle.version == expected.version);
        items.push(item(
            "gradle",
            format!("gradle-{}", expected.version),
            format!("Gradle {}", expected.version),
            if found {
                PreviewStatus::Ready
            } else {
                PreviewStatus::Missing
            },
            if found {
                "installed".to_string()
            } else {
                "not installed".to_string()
            },
        ));
        if !found {
            missing_gradles.push(expected.clone());
        }
    }
    let expected_maven = parse_preset(&snapshot.mirrors.maven_preset)
        .ok_or_else(|| Error::Invalid("Invalid Maven mirror preset".into()))?;
    let expected_gradle = parse_preset(&snapshot.mirrors.gradle_preset)
        .ok_or_else(|| Error::Invalid("Invalid Gradle mirror preset".into()))?;
    items.push(item(
        "maven_mirror",
        "maven-mirror",
        "Maven mirror",
        if maven_preset == expected_maven {
            PreviewStatus::Ready
        } else {
            PreviewStatus::Pending
        },
        preset_name(expected_maven).to_string(),
    ));
    items.push(item(
        "gradle_mirror",
        "gradle-mirror",
        "Gradle mirror",
        if gradle_preset == expected_gradle {
            PreviewStatus::Ready
        } else {
            PreviewStatus::Pending
        },
        preset_name(expected_gradle).to_string(),
    ));
    for (kind, expected, actual) in [
        (
            "theme",
            snapshot.preferences.theme.as_str(),
            theme_name(config.theme),
        ),
        (
            "language",
            snapshot.preferences.language.as_str(),
            language_name(config.language),
        ),
    ] {
        items.push(item(
            "preference",
            kind,
            kind,
            if expected == actual {
                PreviewStatus::Ready
            } else {
                PreviewStatus::Pending
            },
            expected,
        ));
    }
    if config.close_to_tray != snapshot.preferences.close_to_tray {
        items.push(item(
            "preference",
            "close_to_tray",
            "close_to_tray",
            PreviewStatus::Pending,
            snapshot.preferences.close_to_tray.to_string(),
        ));
    }
    Ok(SnapshotPreview {
        items,
        missing_jdks,
        missing_mavens,
        missing_gradles,
        download_majors,
    })
}

fn matching_jdk(config: &Config, expected: &SnapshotJdk) -> Option<String> {
    config
        .jdks
        .iter()
        .find(|jdk| {
            jdk.major_version == expected.major_version
                && jdk.vendor == expected.vendor
                && jdk.version == expected.version
                && jdk.arch == expected.arch
        })
        .map(|jdk| jdk.id.clone())
}

/// Apply the confirmed parts of a snapshot. Existing environment backups and
/// mirror managers are reused, so every write remains reversible.
pub fn apply_snapshot(
    store: &ConfigStore,
    profile: &Path,
    snapshot: &Snapshot,
    options: &ApplyOptions,
) -> Result<ApplyResult> {
    let mut applied = Vec::new();
    let mut skipped = Vec::new();
    let current = store.load()?;

    if options.apply_preferences {
        let theme = parse_theme(&snapshot.preferences.theme)
            .ok_or_else(|| Error::Invalid("Invalid snapshot theme".into()))?;
        let language = parse_language(&snapshot.preferences.language)
            .ok_or_else(|| Error::Invalid("Invalid snapshot language".into()))?;
        let settings = Settings {
            jdks_dir: current.jdks_dir.clone(),
            sync_system_java_home: current.sync_system_java_home,
            proxy: current.proxy.clone(),
            theme,
            language,
            close_to_tray: snapshot.preferences.close_to_tray,
            launch_at_login: current.launch_at_login,
        };
        management::save_settings(store, &settings, &std::env::current_exe()?, profile)?;
        applied.push("preferences".into());
    } else {
        skipped.push("preferences".into());
    }

    if options.activate_matching {
        let config = store.load()?;
        let mut global = config.global_jdk_id.clone();
        let mut active_maven = config.active_maven_id.clone();
        let mut active_gradle = config.active_gradle_id.clone();
        for expected in &snapshot.jdks {
            if let Some(id) = matching_jdk(&config, expected) {
                if expected.is_global {
                    global = Some(id);
                    applied.push(format!("jdk:{}", expected.major_version));
                }
            } else {
                skipped.push(format!("jdk:{}", expected.major_version));
            }
        }
        for expected in &snapshot.mavens {
            let found = config
                .mavens
                .iter()
                .find(|maven| maven.version == expected.version);
            if expected.is_active {
                if let Some(found) = found {
                    active_maven = Some(found.id.clone());
                    applied.push(format!("maven:{}", expected.version));
                } else {
                    skipped.push(format!("maven:{}", expected.version));
                }
            }
        }
        for expected in &snapshot.gradles {
            let found = config
                .gradles
                .iter()
                .find(|gradle| gradle.version == expected.version);
            if expected.is_active {
                if let Some(found) = found {
                    active_gradle = Some(found.id.clone());
                    applied.push(format!("gradle:{}", expected.version));
                } else {
                    skipped.push(format!("gradle:{}", expected.version));
                }
            }
        }
        if global != config.global_jdk_id {
            if let Some(id) = global.as_deref() {
                let activation = crate::shims::activate_for_desktop(store, id, profile)?;
                if let Some(path) = activation.environment_backup {
                    store.update(|config| {
                        config.last_environment_backup = Some(path);
                        Ok(())
                    })?;
                }
            }
        }
        if active_maven != config.active_maven_id || active_gradle != config.active_gradle_id {
            store.update(|config| {
                config.active_maven_id = active_maven;
                config.active_gradle_id = active_gradle;
                Ok(())
            })?;
        }
    } else {
        skipped.push("selection".into());
    }

    if options.apply_mirrors {
        let maven_preset = parse_preset(&snapshot.mirrors.maven_preset)
            .ok_or_else(|| Error::Invalid("Invalid Maven mirror preset".into()))?;
        if maven_preset != MirrorPreset::Custom {
            maven::update_maven_settings(store, profile, Some(maven_preset), None)?;
            applied.push("maven_mirror".into());
        } else {
            skipped.push("maven_mirror".into());
        }
        let gradle_preset = parse_preset(&snapshot.mirrors.gradle_preset)
            .ok_or_else(|| Error::Invalid("Invalid Gradle mirror preset".into()))?;
        if gradle_preset != MirrorPreset::Custom {
            gradle::apply_gradle_mirror(store, profile, gradle_preset)?;
            applied.push("gradle_mirror".into());
        } else {
            skipped.push("gradle_mirror".into());
        }
    } else {
        skipped.push("mirrors".into());
    }

    if options.apply_metadata {
        let config = store.load()?;
        for expected in &snapshot.jdks {
            if expected.alias.is_none() && expected.note.is_none() {
                continue;
            }
            if let Some(id) = matching_jdk(&config, expected) {
                match management::update_jdk_meta(
                    store,
                    &id,
                    expected.alias.clone(),
                    expected.note.clone(),
                ) {
                    Ok(_) => applied.push(format!("jdk_meta:{}", expected.major_version)),
                    Err(_) => skipped.push(format!("jdk_meta:{}", expected.major_version)),
                }
            }
        }
        for expected in &snapshot.mavens {
            if expected.alias.is_none() && expected.note.is_none() {
                continue;
            }
            if let Some(found) = config
                .mavens
                .iter()
                .find(|maven| maven.version == expected.version)
            {
                match maven::update_maven_meta(
                    store,
                    &found.id,
                    expected.alias.as_deref(),
                    expected.note.as_deref(),
                ) {
                    Ok(_) => applied.push(format!("maven_meta:{}", expected.version)),
                    Err(_) => skipped.push(format!("maven_meta:{}", expected.version)),
                }
            }
        }
        for expected in &snapshot.gradles {
            if expected.alias.is_none() && expected.note.is_none() {
                continue;
            }
            if let Some(found) = config
                .gradles
                .iter()
                .find(|gradle| gradle.version == expected.version)
            {
                match gradle::update_gradle_meta(
                    store,
                    &found.id,
                    expected.alias.as_deref(),
                    expected.note.as_deref(),
                ) {
                    Ok(_) => applied.push(format!("gradle_meta:{}", expected.version)),
                    Err(_) => skipped.push(format!("gradle_meta:{}", expected.version)),
                }
            }
        }
    }

    Ok(ApplyResult {
        applied,
        skipped,
        config: store.load()?,
    })
}

/// Path where an imported snapshot JSON may be cached inside JDECK_HOME.
pub fn snapshot_path(store: &ConfigStore) -> PathBuf {
    store.home().join("snapshots")
}

pub fn save_snapshot_file(store: &ConfigStore, name: &str, contents: &str) -> Result<PathBuf> {
    if name.is_empty() || name.contains(['\\', '/', ':']) || name.len() > 64 {
        return Err(Error::Invalid("Invalid snapshot name".into()));
    }
    let directory = snapshot_path(store);
    fs::create_dir_all(&directory)?;
    let path = directory.join(format!("{name}.json"));
    fs::write(&path, contents)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Jdk, JdkSource, MavenInstall, MavenSource, ProxyConfig};

    fn fixture(with_maven: bool) -> (tempfile::TempDir, ConfigStore, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("jdeck home sensitive");
        let profile = temp.path().join("profile sensitive");
        fs::create_dir_all(profile.join(".m2")).unwrap();
        let store = ConfigStore::new(home.clone());
        let mut config = Config::new(&home);
        config.proxy = ProxyConfig {
            enabled: true,
            url: "http://user:secret@proxy.internal:8080".into(),
        };
        config.jdks.push(Jdk {
            id: "jdk21".into(),
            name: "Private name".into(),
            version: "21.0.1".into(),
            major_version: 21,
            vendor: "Example Vendor".into(),
            arch: "x86_64".into(),
            path: home.join("jdks").join("private"),
            source: JdkSource::Managed,
            size_bytes: 123,
            alias: None,
            note: None,
        });
        config.global_jdk_id = Some("jdk21".into());
        if with_maven {
            config.mavens.push(MavenInstall {
                id: "maven-3.9.9".into(),
                name: "Private Maven".into(),
                version: "3.9.9".into(),
                path: home.join("mavens").join("private"),
                source: MavenSource::Managed,
                size_bytes: 42,
                alias: None,
                note: None,
            });
            config.active_maven_id = Some("maven-3.9.9".into());
        }
        fs::create_dir_all(&home).unwrap();
        fs::write(
            home.join("config.json"),
            serde_json::to_vec(&config).unwrap(),
        )
        .unwrap();
        (temp, store, profile)
    }

    #[test]
    fn exported_snapshot_never_contains_paths_names_or_credentials() {
        let (_temp, store, profile) = fixture(true);
        let snapshot = export_snapshot(&store, &profile).unwrap();
        let text = serde_json::to_string(&snapshot).unwrap();
        for forbidden in [
            "jdeck home",
            "profile sensitive",
            "Private name",
            "Private Maven",
            "secret",
            "proxy.internal",
            ":\\",
            "/home/",
            "C:\\",
        ] {
            assert!(
                !text.contains(forbidden),
                "snapshot leaked {forbidden}: {text}"
            );
        }
        assert_eq!(snapshot.schema_version, 1);
        assert_eq!(snapshot.jdks.len(), 1);
        assert!(snapshot.jdks[0].is_global);
        assert_eq!(snapshot.mavens[0].version, "3.9.9");
        assert!(snapshot.mavens[0].is_active);
        assert_eq!(parse_snapshot(text.as_bytes()).unwrap(), snapshot);
    }

    #[test]
    fn preview_reports_ready_missing_and_pending_items() {
        let (_temp, store, profile) = fixture(false);
        let mut snapshot = export_snapshot(&store, &profile).unwrap();
        snapshot.mavens.push(SnapshotMaven {
            version: "3.9.9".into(),
            is_active: true,
            alias: None,
            note: None,
        });
        snapshot.jdks.push(SnapshotJdk {
            major_version: 8,
            vendor: "Missing Vendor".into(),
            version: "1.8.0_432".into(),
            arch: "x86_64".into(),
            is_global: false,
            alias: None,
            note: None,
        });
        snapshot.preferences.theme = "light".into();
        let preview = preview_snapshot(&store, &profile, &snapshot).unwrap();
        assert!(preview
            .items
            .iter()
            .any(|item| item.kind == "jdk" && item.status == PreviewStatus::Ready));
        assert_eq!(preview.missing_jdks.len(), 1);
        assert_eq!(preview.missing_mavens.len(), 1);
        assert_eq!(preview.download_majors, vec![8]);
        assert!(preview
            .items
            .iter()
            .any(|item| item.key == "theme" && item.status == PreviewStatus::Pending));
    }

    #[test]
    fn apply_updates_only_confirmed_parts_and_rejects_corrupt_input() {
        let (_temp, store, profile) = fixture(true);
        let mut snapshot = export_snapshot(&store, &profile).unwrap();
        snapshot.preferences.theme = "light".into();
        snapshot.preferences.language = "en-US".into();
        let result = apply_snapshot(
            &store,
            &profile,
            &snapshot,
            &ApplyOptions {
                apply_mirrors: false,
                apply_preferences: true,
                activate_matching: true,
                apply_metadata: false,
            },
        )
        .unwrap();
        assert!(result.applied.contains(&"preferences".to_string()));
        assert_eq!(result.config.theme, Theme::Light);
        assert_eq!(result.config.language, Language::EnUs);
        assert_eq!(
            result.config.active_maven_id.as_deref(),
            Some("maven-3.9.9")
        );
        assert!(result.skipped.contains(&"mirrors".to_string()));
        let mut bytes = serde_json::to_vec(&snapshot).unwrap();
        bytes.extend_from_slice(b"{}");
        assert!(parse_snapshot(&bytes).is_err());

        // Frontend sends camelCase keys; serde aliases must accept them cleanly.
        let camel: ApplyOptions = serde_json::from_str(
            r#"{"applyMirrors":true,"applyPreferences":true,"activateMatching":true}"#,
        )
        .unwrap();
        assert!(camel.apply_mirrors && camel.apply_preferences && camel.activate_matching);
    }

    #[test]
    fn utc_timestamp_is_iso_shaped() {
        let stamp = timestamp().unwrap();
        assert_eq!(stamp.len(), 20);
        assert!(stamp.ends_with('Z'));
        assert!(stamp.chars().nth(4) == Some('-'));
    }

    #[test]
    fn gradle_snapshot_is_sanitized_and_legacy_snapshots_still_parse() {
        let (_temp, store, profile) = fixture(true);
        store
            .update(|config| {
                config.gradles.push(crate::model::GradleInstall {
                    id: "gradle-8.10.2".into(),
                    name: "Private Gradle".into(),
                    version: "8.10.2".into(),
                    path: store.home().join("gradles").join("private"),
                    source: crate::model::GradleSource::Managed,
                    size_bytes: 99,
                    alias: None,
                    note: None,
                });
                config.active_gradle_id = Some("gradle-8.10.2".into());
                Ok(())
            })
            .unwrap();
        let snapshot = export_snapshot(&store, &profile).unwrap();
        let text = serde_json::to_string(&snapshot).unwrap();
        assert!(!text.contains("Private Gradle"));
        assert!(!text.contains("private"));
        assert_eq!(snapshot.gradles.len(), 1);
        assert_eq!(snapshot.gradles[0].version, "8.10.2");
        assert!(snapshot.gradles[0].is_active);

        // Legacy v0.4/v0.5 snapshot without "gradles" field must deserialize cleanly.
        let mut value: serde_json::Value = serde_json::to_value(&snapshot).unwrap();
        value.as_object_mut().unwrap().remove("gradles");
        let legacy = parse_snapshot(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(legacy.gradles.is_empty());

        // Preview reports missing Gradle versions.
        let mut with_missing = snapshot;
        with_missing.gradles.push(SnapshotGradle {
            version: "9.0.0".into(),
            is_active: false,
            alias: None,
            note: None,
        });
        let preview = preview_snapshot(&store, &profile, &with_missing).unwrap();
        assert_eq!(preview.missing_gradles.len(), 1);
        assert_eq!(preview.missing_gradles[0].version, "9.0.0");
    }

    #[test]
    fn snapshot_jdk_preserves_alias_and_note_and_parses_legacy() {
        let (_temp, store, profile) = fixture(true);
        store
            .update(|config| {
                config.jdks[0].alias = Some("work17".into());
                config.jdks[0].note = Some("Primary backend".into());
                Ok(())
            })
            .unwrap();
        let snapshot = export_snapshot(&store, &profile).unwrap();
        assert_eq!(snapshot.jdks[0].alias.as_deref(), Some("work17"));
        assert_eq!(snapshot.jdks[0].note.as_deref(), Some("Primary backend"));

        // Legacy snapshot without alias/note still deserializes cleanly.
        let mut value: serde_json::Value = serde_json::to_value(&snapshot).unwrap();
        for item in value["jdks"].as_array_mut().unwrap() {
            item.as_object_mut().unwrap().remove("alias");
            item.as_object_mut().unwrap().remove("note");
        }
        let legacy = parse_snapshot(&serde_json::to_vec(&value).unwrap()).unwrap();
        assert_eq!(legacy.jdks[0].alias, None);
        assert_eq!(legacy.jdks[0].note, None);
    }
}
