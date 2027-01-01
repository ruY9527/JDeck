use super::{directory_size, io, unique_id};
use crate::{config::ConfigStore, Error, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::{
    download,
    model::{platform_path_key, Config},
    transport::{self, CurlClient},
};
use sha2::{Digest, Sha256};
use std::sync::atomic::AtomicBool;

pub use crate::model::{GradleInstall, GradleSource};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GradleCatalogEntry {
    pub version: String,
    pub archive: String,
    pub official_url: String,
    pub mirror_url: String,
    pub checksum_url: String,
    pub mirror_checksum_url: String,
    pub sha256: Option<String>,
}

pub fn gradle_catalog() -> Vec<GradleCatalogEntry> {
    ["8.10.2", "8.8", "7.6.4"]
        .into_iter()
        .map(|version| {
            let archive = format!("gradle-{version}-bin.zip");
            let official_url = format!("https://services.gradle.org/distributions/{archive}");
            let mirror_url = format!("https://mirrors.cloud.tencent.com/gradle/{archive}");
            GradleCatalogEntry {
                version: version.into(),
                archive,
                official_url: official_url.clone(),
                mirror_checksum_url: format!("{official_url}.sha256"),
                mirror_url,
                checksum_url: format!("{official_url}.sha256"),
                sha256: None,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GradleProgress {
    pub stage: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: u64,
}

impl GradleProgress {
    fn stage(name: &str) -> Self {
        Self {
            stage: name.into(),
            bytes: 0,
            total: None,
            speed: 0,
        }
    }
}

pub(super) fn gradle_id(version: &str, path: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    platform_path_key(path).hash(&mut hasher);
    let suffix = format!("{:08x}", hasher.finish() as u32);
    format!("gradle-{version}-{suffix}")
}

/// Parse the exact version from `lib/gradle-core-<version>.jar`.
pub fn parse_gradle_core_version(directory: &Path) -> Result<String> {
    let lib = directory.join("lib");
    let mut versions = Vec::new();
    for entry in fs::read_dir(&lib).map_err(|error| io("read Gradle lib", &lib, error))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("gradle-core-") else {
            continue;
        };
        let Some(version) = rest.strip_suffix(".jar") else {
            continue;
        };
        if version.is_empty()
            || !version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        {
            continue;
        }
        versions.push(version.to_string());
    }
    versions.sort();
    versions.dedup();
    match versions.as_slice() {
        [version] => Ok(version.clone()),
        [] => Err(Error::Invalid(format!(
            "No gradle-core-<version>.jar found in {}",
            lib.display()
        ))),
        _ => Err(Error::Invalid(format!(
            "Multiple Gradle core versions found in {}",
            lib.display()
        ))),
    }
}

pub(super) fn healthy_gradle(path: &Path) -> Result<String> {
    #[cfg(target_os = "windows")]
    let script = path.join("bin").join("gradle.bat");
    #[cfg(not(target_os = "windows"))]
    let script = path.join("bin").join("gradle");
    if !script.is_file() {
        return Err(Error::Invalid(format!(
            "Gradle is missing its launcher: {}",
            path.display()
        )));
    }
    parse_gradle_core_version(path)
}

pub fn gradles_dir(store: &ConfigStore) -> Result<PathBuf> {
    let config = store.load()?;
    Ok(config
        .gradles_dir
        .unwrap_or_else(|| store.home().join("gradles")))
}

pub fn gradles_to_pretty_json(gradles: &[GradleInstall]) -> Result<String> {
    Ok(serde_json::to_string_pretty(gradles)?)
}

pub fn list_gradles(store: &ConfigStore) -> Result<Vec<GradleInstall>> {
    Ok(store.load()?.gradles)
}

pub fn active_gradle(store: &ConfigStore) -> Result<Option<GradleInstall>> {
    let config = store.load()?;
    Ok(config
        .active_gradle_id
        .as_ref()
        .and_then(|id| config.gradles.iter().find(|item| &item.id == id).cloned()))
}

pub fn import_gradle(store: &ConfigStore, directory: &Path) -> Result<GradleInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    let path = directory
        .canonicalize()
        .map_err(|error| io("open Gradle", directory, error))?;
    if !path.is_dir() {
        return Err(Error::Invalid("Gradle directory is missing".into()));
    }
    let version = healthy_gradle(&path)?;
    let existing = store.load()?.gradles;
    if let Some(found) = existing
        .iter()
        .find(|item| platform_path_key(&item.path) == platform_path_key(&path))
    {
        return Ok(found.clone());
    }
    let id = if existing.iter().any(|item| item.version == version) {
        gradle_id(&version, &path)
    } else {
        format!("gradle-{version}")
    };
    let install = GradleInstall {
        id,
        name: format!("Gradle {version}"),
        version,
        path: path.clone(),
        source: GradleSource::Imported,
        size_bytes: directory_size(&path).unwrap_or(0),
        alias: None,
        note: None,
    };
    store.update(|config| {
        config.gradles.push(install.clone());
        Ok(())
    })?;
    Ok(install)
}

pub(super) fn parse_sha256_sidecar(text: &str) -> Option<String> {
    for line in text.lines() {
        let digest = line.split_whitespace().next().unwrap_or_default();
        if digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

pub(super) fn verify_sha256_file(path: &Path, expected: &str) -> Result<()> {
    if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Invalid("Invalid SHA-256 digest".into()));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if actual != expected.to_ascii_lowercase() {
        return Err(Error::Invalid(format!(
            "SHA-256 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(())
}

pub(super) fn real_child_of(child: &Path, parent: &Path) -> Result<()> {
    if fs::read_link(child).is_ok() {
        return Err(Error::Invalid("Refusing to follow a directory link".into()));
    }
    let child = child
        .canonicalize()
        .map_err(|error| io("resolve", child, error))?;
    let parent = parent
        .canonicalize()
        .map_err(|error| io("resolve", parent, error))?;
    if child.parent() != Some(parent.as_path()) {
        return Err(Error::Invalid(
            "Gradle directory must be a direct child of the managed directory".into(),
        ));
    }
    Ok(())
}

pub fn install_gradle(
    store: &ConfigStore,
    version: &str,
    use_mirror: bool,
    cancel: &AtomicBool,
    mut progress: impl FnMut(GradleProgress),
) -> Result<GradleInstall> {
    transport::check_cancel(cancel)?;
    let entry = gradle_catalog()
        .into_iter()
        .find(|entry| entry.version == version)
        .ok_or_else(|| Error::Invalid(format!("Gradle {version} is not in the curated catalog")))?;
    let config = store.load()?;
    progress(GradleProgress::stage("metadata"));
    let client = CurlClient::new(config.proxy.clone());
    let expected = match &entry.sha256 {
        Some(digest) => digest.clone(),
        None => {
            let checksum_url = if use_mirror {
                &entry.mirror_checksum_url
            } else {
                &entry.checksum_url
            };
            let text = String::from_utf8(client.get(checksum_url, cancel)?)
                .map_err(|error| Error::Invalid(error.to_string()))?;
            parse_sha256_sidecar(&text)
                .ok_or_else(|| Error::Invalid("Checksum sidecar has no SHA-256 digest".into()))?
        }
    };
    let root = gradles_dir(store)?;
    fs::create_dir_all(&root)?;
    let staging = root.join(".jdeck-staging");
    fs::create_dir_all(&staging)?;
    real_child_of(&staging, &root)?;
    let archive = tempfile::NamedTempFile::new_in(&staging)?;
    let url = if use_mirror {
        &entry.mirror_url
    } else {
        &entry.official_url
    };
    client.download(url, archive.path(), cancel, |bytes, total, speed| {
        progress(GradleProgress {
            stage: "downloading".into(),
            bytes,
            total,
            speed: speed as u64,
        })
    })?;
    progress(GradleProgress::stage("verifying"));
    verify_sha256_file(archive.path(), &expected)?;
    progress(GradleProgress::stage("extracting"));
    let unpacked = tempfile::tempdir_in(&staging)?;
    download::extract_archive(archive.path(), unpacked.path(), cancel)?;
    let mut candidates = Vec::new();
    let mut stack = vec![unpacked.path().to_path_buf()];
    while let Some(directory) = stack.pop() {
        transport::check_cancel(cancel)?;
        if directory.join("bin").join("gradle").is_file() {
            candidates.push(directory);
            continue;
        }
        for item in fs::read_dir(&directory)? {
            let path = item?.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.is_dir() && !meta.file_type().is_symlink() {
                stack.push(path);
            }
        }
    }
    let source = candidates
        .into_iter()
        .next()
        .ok_or_else(|| Error::Invalid("Archive has no bin/gradle directory".into()))?;
    let detected = parse_gradle_core_version(&source)?;
    if detected != version {
        return Err(Error::Invalid(format!(
            "Archive reports Gradle {detected}, expected {version}"
        )));
    }
    progress(GradleProgress::stage("installing"));
    let install = commit_gradle_install(store, version, &source, &root, cancel)?;
    progress(GradleProgress::stage("completed"));
    Ok(install)
}

pub(super) fn commit_gradle_install(
    store: &ConfigStore,
    version: &str,
    source: &Path,
    root: &Path,
    cancel: &AtomicBool,
) -> Result<GradleInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    if fs::read_link(root).is_ok() {
        return Err(Error::Invalid("Refusing to follow a directory link".into()));
    }
    if gradles_dir(store)? != root {
        return Err(Error::Invalid(
            "Gradle storage changed during installation; retry".into(),
        ));
    }
    let id = format!("gradle-{version}");
    if id.contains(['/', '\\', '\0']) || id == "." || id == ".." {
        return Err(Error::Invalid("Invalid Gradle version identifier".into()));
    }
    let target = root.join(&id);
    if target.parent() != Some(root) {
        return Err(Error::Invalid(
            "Gradle directory must be a direct child of the managed directory".into(),
        ));
    }
    if target.exists() || store.load()?.gradles.iter().any(|item| item.id == id) {
        return Err(Error::Invalid(
            "This Gradle version is already installed".into(),
        ));
    }
    let install = GradleInstall {
        id,
        name: format!("Gradle {version}"),
        version: version.to_string(),
        path: target.clone(),
        source: GradleSource::Managed,
        size_bytes: directory_size(source).unwrap_or(0),
        alias: None,
        note: None,
    };
    transport::check_cancel(cancel)?;
    fs::rename(source, &target)?;
    if let Err(error) = real_child_of(&target, root).and_then(|()| {
        store.update(|config| {
            config.gradles.push(install.clone());
            Ok(())
        })
    }) {
        if target.exists() {
            let rollback = root.join(format!(".jdeck-rollback-{version}"));
            let _ = fs::rename(&target, &rollback);
            let _ = fs::remove_dir_all(&rollback);
        }
        return Err(error);
    }
    Ok(install)
}

pub(super) fn safe_remove_tree(path: &Path) -> Result<()> {
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for item in fs::read_dir(&directory)? {
            let entry = item?;
            let meta = fs::symlink_metadata(entry.path())?;
            if meta.file_type().is_symlink() {
                return Err(Error::Invalid(format!(
                    "Refusing to delete a directory containing links: {}",
                    entry.path().display()
                )));
            }
            if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    fs::remove_dir_all(path)?;
    Ok(())
}

pub fn remove_gradle(store: &ConfigStore, id: &str) -> Result<()> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .gradles
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Gradle".into()))?
        .clone();
    if config.active_gradle_id.as_deref() == Some(id) {
        return Err(Error::Invalid("Cannot remove the active Gradle".into()));
    }
    if config
        .projects
        .iter()
        .any(|project| project.gradle_id.as_deref() == Some(id))
    {
        return Err(Error::Invalid(
            "Cannot remove a Gradle bound to a project".into(),
        ));
    }
    let mut quarantined = None;
    if install.source == GradleSource::Managed && fs::symlink_metadata(&install.path).is_ok() {
        let root = gradles_dir(store)?;
        real_child_of(&install.path, &root)?;
        let trash = root.join(format!(".jdeck-trash-{}", unique_id()));
        fs::rename(&install.path, &trash)?;
        quarantined = Some(trash);
    }
    if let Err(error) = store.update(|config| {
        config.gradles.retain(|item| item.id != id);
        Ok(())
    }) {
        if let Some(trash) = &quarantined {
            fs::rename(trash, &install.path)?;
        }
        return Err(error);
    }
    if let Some(trash) = quarantined {
        safe_remove_tree(&trash)?;
    }
    Ok(())
}

pub fn activate_gradle(store: &ConfigStore, id: &str) -> Result<Config> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .gradles
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Gradle".into()))?;
    healthy_gradle(&install.path)?;
    store.update(|config| {
        config.active_gradle_id = Some(id.to_string());
        Ok(())
    })
}

/// Update optional `alias` (validated unique, case-insensitive) and `note` for a Gradle install.
pub fn update_gradle_meta(
    store: &ConfigStore,
    id: &str,
    alias: Option<&str>,
    note: Option<&str>,
) -> Result<Config> {
    let normalized_alias = alias
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let normalized_note = note
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    store.update(|config| {
        if let Some(target_alias) = &normalized_alias {
            if config.gradles.iter().any(|gradle| {
                gradle.id != id
                    && gradle
                        .alias
                        .as_deref()
                        .is_some_and(|existing| existing.eq_ignore_ascii_case(target_alias))
            }) {
                return Err(Error::Invalid(format!(
                    "Gradle alias '{target_alias}' is already in use"
                )));
            }
        }
        let target = config
            .gradles
            .iter_mut()
            .find(|gradle| gradle.id == id)
            .ok_or_else(|| Error::Invalid("Unknown Gradle".into()))?;
        target.alias = normalized_alias;
        target.note = normalized_note;
        Ok(())
    })
}

// ---------------------------------------------------------------------------
