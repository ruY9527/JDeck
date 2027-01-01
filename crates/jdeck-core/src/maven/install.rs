use super::{directory_size, io, unique_id};
use crate::{config::ConfigStore, Error, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::{
    download,
    model::Config,
    transport::{self, CurlClient},
};
use sha2::{Digest, Sha512};
use std::sync::atomic::AtomicBool;

pub use crate::model::{MavenInstall, MavenSource};

/// A curated stable release. Checksums are verified against the Apache
/// `.sha512` sidecar (HTTPS) before extraction; `sha512` may pin a value when
/// one has been recorded locally.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenCatalogEntry {
    pub version: String,
    pub archive: String,
    pub official_url: String,
    pub mirror_url: String,
    pub checksum_url: String,
    pub mirror_checksum_url: String,
    pub sha512: Option<String>,
}

pub fn maven_catalog() -> Vec<MavenCatalogEntry> {
    ["3.9.9", "3.9.8", "3.8.8", "3.6.3"]
        .into_iter()
        .map(|version| {
            let archive = format!("apache-maven-{version}-bin.tar.gz");
            let official_url = format!(
                "https://archive.apache.org/dist/maven/maven-3/{version}/binaries/{archive}"
            );
            let mirror_url = format!(
                "https://mirrors.aliyun.com/apache/maven/maven-3/{version}/binaries/{archive}"
            );
            MavenCatalogEntry {
                version: version.into(),
                archive,
                official_url: official_url.clone(),
                mirror_checksum_url: format!("{mirror_url}.sha512"),
                mirror_url,
                checksum_url: format!("{official_url}.sha512"),
                sha512: None,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenProgress {
    pub stage: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: u64,
}

impl MavenProgress {
    fn stage(name: &str) -> Self {
        Self {
            stage: name.into(),
            bytes: 0,
            total: None,
            speed: 0,
        }
    }
}

/// Stable, path-scoped identifier for an imported distribution.
pub(super) fn maven_id(version: &str, path: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hasher);
    let suffix = format!("{:08x}", hasher.finish() as u32);
    format!("maven-{version}-{suffix}")
}

/// Parse the exact version from `lib/maven-core-<version>.jar`.
pub fn parse_maven_core_version(directory: &Path) -> Result<String> {
    let lib = directory.join("lib");
    let mut versions = Vec::new();
    for entry in fs::read_dir(&lib).map_err(|error| io("read Maven lib", &lib, error))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("maven-core-") else {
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
            "No maven-core-<version>.jar found in {}",
            lib.display()
        ))),
        _ => Err(Error::Invalid(format!(
            "Multiple Maven core versions found in {}",
            lib.display()
        ))),
    }
}

pub(super) fn healthy_maven(path: &Path) -> Result<String> {
    // Apache Maven ships `bin/mvn` on Unix and `bin/mvn.cmd` on Windows; there
    // is no `mvn.exe`, so the native executable suffix must not be appended.
    #[cfg(target_os = "windows")]
    let script = path.join("bin").join("mvn.cmd");
    #[cfg(not(target_os = "windows"))]
    let script = path.join("bin").join("mvn");
    if !script.is_file() {
        return Err(Error::Invalid(format!(
            "Maven is missing its launcher: {}",
            path.display()
        )));
    }
    parse_maven_core_version(path)
}

pub fn mavens_dir(store: &ConfigStore) -> Result<PathBuf> {
    let config = store.load()?;
    Ok(config
        .mavens_dir
        .unwrap_or_else(|| store.home().join("mavens")))
}

pub fn mavens_to_pretty_json(mavens: &[MavenInstall]) -> Result<String> {
    Ok(serde_json::to_string_pretty(mavens)?)
}

pub fn list_mavens(store: &ConfigStore) -> Result<Vec<MavenInstall>> {
    Ok(store.load()?.mavens)
}

pub fn active_maven(store: &ConfigStore) -> Result<Option<MavenInstall>> {
    let config = store.load()?;
    Ok(config
        .active_maven_id
        .as_ref()
        .and_then(|id| config.mavens.iter().find(|maven| &maven.id == id).cloned()))
}

/// Register a local Maven distribution. Re-importing the same directory is
/// idempotent; a different directory with the same version gets a unique ID.
pub fn import_maven(store: &ConfigStore, directory: &Path) -> Result<MavenInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    let path = directory
        .canonicalize()
        .map_err(|error| io("open Maven", directory, error))?;
    if !path.is_dir() {
        return Err(Error::Invalid("Maven directory is missing".into()));
    }
    let version = healthy_maven(&path)?;
    let existing = store.load()?.mavens;
    if let Some(found) = existing.iter().find(|maven| {
        crate::model::platform_path_key(&maven.path) == crate::model::platform_path_key(&path)
    }) {
        return Ok(found.clone());
    }
    let id = if existing.iter().any(|maven| maven.version == version) {
        maven_id(&version, &path)
    } else {
        format!("maven-{version}")
    };
    let install = MavenInstall {
        id,
        name: format!("Apache Maven {version}"),
        version,
        path: path.clone(),
        source: MavenSource::Imported,
        size_bytes: directory_size(&path).unwrap_or(0),
        alias: None,
        note: None,
    };
    store.update(|config| {
        config.mavens.push(install.clone());
        Ok(())
    })?;
    Ok(install)
}

pub(super) fn parse_checksum(text: &str) -> Option<String> {
    for line in text.lines() {
        let digest = line.split_whitespace().next().unwrap_or_default();
        if digest.len() == 128 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

pub(super) fn verify_sha512(path: &Path, expected: &str) -> Result<()> {
    if expected.len() != 128 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Invalid("Invalid SHA-512 digest".into()));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha512::new();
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
            "SHA-512 mismatch: expected {expected}, got {actual}"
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
            "Maven directory must be a direct child of the managed directory".into(),
        ));
    }
    Ok(())
}

/// Download, verify, extract and register a curated Maven version. The archive
/// is never trusted until its SHA-512 sidecar has been checked over HTTPS.
pub fn install_maven(
    store: &ConfigStore,
    version: &str,
    use_mirror: bool,
    cancel: &AtomicBool,
    mut progress: impl FnMut(MavenProgress),
) -> Result<MavenInstall> {
    // The integration lock is only taken for the final commit: holding it for a
    // multi-minute download would block JDK switching, scans and imports.
    transport::check_cancel(cancel)?;
    let entry = maven_catalog()
        .into_iter()
        .find(|entry| entry.version == version)
        .ok_or_else(|| Error::Invalid(format!("Maven {version} is not in the curated catalog")))?;
    let config = store.load()?;
    progress(MavenProgress::stage("metadata"));
    let client = CurlClient::new(config.proxy.clone());
    let expected = match &entry.sha512 {
        Some(digest) => digest.clone(),
        None => {
            let checksum_url = if use_mirror {
                &entry.mirror_checksum_url
            } else {
                &entry.checksum_url
            };
            let text = String::from_utf8(client.get(checksum_url, cancel)?)
                .map_err(|error| Error::Invalid(error.to_string()))?;
            parse_checksum(&text)
                .ok_or_else(|| Error::Invalid("Checksum sidecar has no SHA-512 digest".into()))?
        }
    };
    let root = mavens_dir(store)?;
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
        progress(MavenProgress {
            stage: "downloading".into(),
            bytes,
            total,
            speed: speed as u64,
        })
    })?;
    progress(MavenProgress::stage("verifying"));
    verify_sha512(archive.path(), &expected)?;
    progress(MavenProgress::stage("extracting"));
    let unpacked = tempfile::tempdir_in(&staging)?;
    download::extract_archive(archive.path(), unpacked.path(), cancel)?;
    let mut candidates = Vec::new();
    let mut stack = vec![unpacked.path().to_path_buf()];
    while let Some(directory) = stack.pop() {
        transport::check_cancel(cancel)?;
        if directory.join("bin").join("mvn").is_file() {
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
        .ok_or_else(|| Error::Invalid("Archive has no bin/mvn directory".into()))?;
    let detected = parse_maven_core_version(&source)?;
    if detected != version {
        return Err(Error::Invalid(format!(
            "Archive reports Maven {detected}, expected {version}"
        )));
    }
    progress(MavenProgress::stage("installing"));
    let install = commit_maven_install(store, version, &source, &root, cancel)?;
    progress(MavenProgress::stage("completed"));
    Ok(install)
}

pub(super) fn commit_maven_install(
    store: &ConfigStore,
    version: &str,
    source: &Path,
    root: &Path,
    cancel: &AtomicBool,
) -> Result<MavenInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    if fs::read_link(root).is_ok() {
        return Err(Error::Invalid("Refusing to follow a directory link".into()));
    }
    if mavens_dir(store)? != root {
        return Err(Error::Invalid(
            "Maven storage changed during installation; retry".into(),
        ));
    }
    let id = format!("maven-{version}");
    if id.contains(['/', '\\', '\0']) || id == "." || id == ".." {
        return Err(Error::Invalid("Invalid Maven version identifier".into()));
    }
    let target = root.join(&id);
    if target.parent() != Some(root) {
        return Err(Error::Invalid(
            "Maven directory must be a direct child of the managed directory".into(),
        ));
    }
    if target.exists() || store.load()?.mavens.iter().any(|maven| maven.id == id) {
        return Err(Error::Invalid(
            "This Maven version is already installed".into(),
        ));
    }
    let install = MavenInstall {
        id,
        name: format!("Apache Maven {version}"),
        version: version.to_string(),
        path: target.clone(),
        source: MavenSource::Managed,
        size_bytes: directory_size(source).unwrap_or(0),
        alias: None,
        note: None,
    };
    transport::check_cancel(cancel)?;
    fs::rename(source, &target)?;
    if let Err(error) = real_child_of(&target, root).and_then(|()| {
        store.update(|config| {
            config.mavens.push(install.clone());
            Ok(())
        })
    }) {
        // Roll back the committed directory when validation or the config transaction fails.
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

/// Remove a managed Maven; imported entries only lose their config record.
/// Active versions and project-bound versions are protected.
pub fn remove_maven(store: &ConfigStore, id: &str) -> Result<()> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .mavens
        .iter()
        .find(|maven| maven.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Maven".into()))?
        .clone();
    if config.active_maven_id.as_deref() == Some(id) {
        return Err(Error::Invalid("Cannot remove the active Maven".into()));
    }
    if config
        .projects
        .iter()
        .any(|project| project.maven_id.as_deref() == Some(id))
    {
        return Err(Error::Invalid(
            "Cannot remove a Maven bound to a project".into(),
        ));
    }
    // Quarantine managed files first so a failed config commit can be rolled back
    // instead of leaving a record that points at deleted files.
    let mut quarantined = None;
    if install.source == MavenSource::Managed && fs::symlink_metadata(&install.path).is_ok() {
        let root = mavens_dir(store)?;
        real_child_of(&install.path, &root)?;
        let trash = root.join(format!(".jdeck-trash-{}", unique_id()));
        fs::rename(&install.path, &trash)?;
        quarantined = Some(trash);
    }
    if let Err(error) = store.update(|config| {
        config.mavens.retain(|maven| maven.id != id);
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

/// Atomically switch the globally active Maven after a health check.
pub fn activate_maven(store: &ConfigStore, id: &str) -> Result<Config> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .mavens
        .iter()
        .find(|maven| maven.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Maven".into()))?;
    healthy_maven(&install.path)?;
    store.update(|config| {
        config.active_maven_id = Some(id.to_string());
        Ok(())
    })
}

/// Update optional `alias` (validated unique, case-insensitive) and `note` for a Maven install.
pub fn update_maven_meta(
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
            if config.mavens.iter().any(|maven| {
                maven.id != id
                    && maven
                        .alias
                        .as_deref()
                        .is_some_and(|existing| existing.eq_ignore_ascii_case(target_alias))
            }) {
                return Err(Error::Invalid(format!(
                    "Maven alias '{target_alias}' is already in use"
                )));
            }
        }
        let target = config
            .mavens
            .iter_mut()
            .find(|maven| maven.id == id)
            .ok_or_else(|| Error::Invalid("Unknown Maven".into()))?;
        target.alias = normalized_alias;
        target.note = normalized_note;
        Ok(())
    })
}

// ---------------------------------------------------------------------------
