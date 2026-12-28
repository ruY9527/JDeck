//! Gradle mirror manager.
//!
//! Mirrors are injected through Gradle's official `init.d` hook, so no user
//! `build.gradle` is touched. Every write is preceded by a backup in
//! `<JDECK_HOME>/backups/`, replaced atomically, and never clobbers a script
//! that JDeck does not own or that was edited by hand.

mod cache;
mod install;
mod script;

#[cfg(test)]
mod tests;

pub use cache::*;
pub use install::*;
pub use script::{detect_preset, generated_script, MANAGED_MARKER};
use script::{is_managed, repositories, SCRIPT_NAME};

use crate::{config::ConfigStore, maven::MirrorPreset, Error, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const BACKUP_LIMIT: usize = 30;

fn io(operation: &str, path: &Path, error: std::io::Error) -> Error {
    Error::Io(std::io::Error::new(
        error.kind(),
        format!("{operation} {}: {error}", path.display()),
    ))
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum GradleHomeSource {
    /// `GRADLE_USER_HOME` was set and absolute.
    Environment,
    /// `~/.gradle`.
    Default,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradleBackup {
    pub id: String,
    pub backup_path: Option<PathBuf>,
    pub original_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GradleStatus {
    pub gradle_home: PathBuf,
    pub home_source: GradleHomeSource,
    pub init_script: PathBuf,
    pub script_exists: bool,
    pub script_owned: bool,
    pub preset: MirrorPreset,
    pub repositories: Vec<String>,
    pub caches_dir: PathBuf,
    pub caches_size: Option<u64>,
    pub caches_error: Option<String>,
    pub gradle_path: Option<PathBuf>,
    pub gradle_version: Option<String>,
    pub gradle_error: Option<String>,
    pub backups: Vec<GradleBackup>,
}

#[derive(Debug, Serialize, Deserialize)]
struct BackupReceipt {
    script_path: PathBuf,
    original_exists: bool,
    after_exists: bool,
}

/// `GRADLE_USER_HOME` wins when it is absolute, otherwise `~/.gradle`.
fn resolve_home(profile_home: &Path, environment: Option<OsString>) -> (PathBuf, GradleHomeSource) {
    if let Some(value) = environment {
        let path = PathBuf::from(value);
        if path.is_absolute() {
            return (path, GradleHomeSource::Environment);
        }
    }
    (profile_home.join(".gradle"), GradleHomeSource::Default)
}

pub fn gradle_home(profile_home: &Path) -> (PathBuf, GradleHomeSource) {
    resolve_home(profile_home, std::env::var_os("GRADLE_USER_HOME"))
}

fn script_path(home: &Path) -> PathBuf {
    home.join("init.d").join(SCRIPT_NAME)
}

pub fn inspect_gradle(profile_home: &Path, store: &ConfigStore) -> Result<GradleStatus> {
    let (home, source) = gradle_home(profile_home);
    inspect_gradle_at(store, &home, source, std::env::var_os("PATH"))
}

/// Read-only inspection for a known Gradle user home. Tests use this so they can
/// never read or write the real `~/.gradle` through an inherited environment.
pub fn inspect_gradle_at(
    store: &ConfigStore,
    home: &Path,
    home_source: GradleHomeSource,
    path: Option<OsString>,
) -> Result<GradleStatus> {
    let script = script_path(home);
    let script_text = read_utf8_if_exists(&script)?;
    let script_owned = script_text.as_deref().is_some_and(is_managed);
    let preset = detect_preset(script_text.as_deref());
    let caches = home.join("caches");
    let (caches_size, caches_error) = if caches.is_dir() {
        match directory_size(&caches) {
            Ok(size) => (Some(size), None),
            Err(error) => (None, Some(error.to_string())),
        }
    } else {
        (None, None)
    };
    let gradle_path = find_gradle_in_path(path);
    let (gradle_version, gradle_error) = match &gradle_path {
        Some(executable) => match gradle_version(executable) {
            Ok(version) => (Some(version), None),
            Err(error) => (None, Some(error.to_string())),
        },
        None => (None, None),
    };
    Ok(GradleStatus {
        gradle_home: home.to_path_buf(),
        home_source,
        init_script: script,
        script_exists: script_text.is_some(),
        script_owned,
        preset,
        repositories: repositories(preset)
            .map(|items| items.iter().map(|item| (*item).to_string()).collect())
            .unwrap_or_default(),
        caches_dir: caches,
        caches_size,
        caches_error,
        gradle_path,
        gradle_version,
        gradle_error,
        backups: list_gradle_backups(store)?,
    })
}

pub fn apply_gradle_mirror(
    store: &ConfigStore,
    profile_home: &Path,
    preset: MirrorPreset,
) -> Result<GradleStatus> {
    let (home, source) = gradle_home(profile_home);
    apply_gradle_mirror_at(store, &home, source, preset)
}

/// Same as [`apply_gradle_mirror`] for an explicit Gradle user home.
pub fn apply_gradle_mirror_at(
    store: &ConfigStore,
    home: &Path,
    home_source: GradleHomeSource,
    preset: MirrorPreset,
) -> Result<GradleStatus> {
    if matches!(preset, MirrorPreset::Custom) {
        return Err(Error::Invalid(
            "custom 仅用于识别现有脚本；请选择官方源或四个预设之一".into(),
        ));
    }
    let lock_path = store.home().join("locks").join("gradle-init.lock");
    ensure_parent(&lock_path)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| io("create Gradle init lock", &lock_path, e))?;
    lock.lock_exclusive()
        .map_err(|e| io("lock Gradle init script", &lock_path, e))?;
    let result = apply_locked(store, home, home_source, preset);
    let _ = fs2::FileExt::unlock(&lock);
    result
}

fn apply_locked(
    store: &ConfigStore,
    home: &Path,
    home_source: GradleHomeSource,
    preset: MirrorPreset,
) -> Result<GradleStatus> {
    let script = script_path(home);
    let before = read_utf8_if_exists(&script)?;
    if let Some(text) = &before {
        if !is_managed(text) {
            return Err(Error::Invalid(format!(
                "{} 不是 JDeck 生成的脚本，已停止写入以保护你的配置",
                script.display()
            )));
        }
        if matches!(detect_preset(Some(text)), MirrorPreset::Custom) {
            return Err(Error::Invalid(
                "该初始化脚本已被手工修改，JDeck 不会覆盖。请先删除或从备份恢复。".into(),
            ));
        }
    }
    let after = generated_script(preset);
    if before.as_deref() == after.as_deref() {
        return inspect_gradle_at(store, home, home_source, std::env::var_os("PATH"));
    }
    create_backup(store, &script, before.as_deref(), after.as_deref())?;
    match after {
        Some(text) => write_atomic(&script, text.as_bytes())?,
        None => {
            if script.exists() {
                fs::remove_file(&script)
                    .map_err(|e| io("remove managed Gradle script", &script, e))?;
            }
        }
    }
    prune_backups(store)?;
    inspect_gradle_at(store, home, home_source, std::env::var_os("PATH"))
}

pub fn list_gradle_backups(store: &ConfigStore) -> Result<Vec<GradleBackup>> {
    let mut backups = Vec::new();
    let directory = store.home().join("backups");
    if !directory.is_dir() {
        return Ok(backups);
    }
    for entry in fs::read_dir(&directory).map_err(|e| io("list Gradle backups", &directory, e))? {
        let path = entry
            .map_err(|e| io("read Gradle backup entry", &directory, e))?
            .path();
        if path.extension().and_then(OsStr::to_str) != Some("json") {
            continue;
        }
        let Some(id) = path
            .file_stem()
            .and_then(OsStr::to_str)
            .and_then(valid_backup_id)
        else {
            continue;
        };
        let receipt: BackupReceipt = serde_json::from_slice(
            &fs::read(&path).map_err(|e| io("read Gradle backup receipt", &path, e))?,
        )?;
        backups.push(GradleBackup {
            backup_path: receipt
                .original_exists
                .then(|| original_backup_path(store, id)),
            original_exists: receipt.original_exists,
            id: id.to_string(),
        });
    }
    backups.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(backups)
}

pub fn restore_gradle_backup(
    store: &ConfigStore,
    profile_home: &Path,
    id: &str,
) -> Result<GradleStatus> {
    let (home, source) = gradle_home(profile_home);
    restore_gradle_backup_at(store, &home, source, id)
}

/// Same as [`restore_gradle_backup`] for an explicit Gradle user home.
pub fn restore_gradle_backup_at(
    store: &ConfigStore,
    home: &Path,
    home_source: GradleHomeSource,
    id: &str,
) -> Result<GradleStatus> {
    let id = valid_backup_id(id).ok_or_else(|| Error::Invalid("无效的 Gradle 备份 ID".into()))?;
    let lock_path = store.home().join("locks").join("gradle-init.lock");
    ensure_parent(&lock_path)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| io("create Gradle init lock", &lock_path, e))?;
    lock.lock_exclusive()
        .map_err(|e| io("lock Gradle init script", &lock_path, e))?;
    let result = restore_locked(store, home, home_source, id);
    let _ = fs2::FileExt::unlock(&lock);
    result
}

fn restore_locked(
    store: &ConfigStore,
    home: &Path,
    home_source: GradleHomeSource,
    id: &str,
) -> Result<GradleStatus> {
    let script = script_path(home);
    let receipt_path = backup_receipt_path(store, id);
    let receipt: BackupReceipt = serde_json::from_slice(
        &fs::read(&receipt_path).map_err(|e| io("read Gradle backup receipt", &receipt_path, e))?,
    )?;
    if receipt.script_path != script {
        return Err(Error::Invalid(
            "备份属于另一个 Gradle 用户目录，已停止恢复".into(),
        ));
    }
    let after = read_utf8_if_exists(&after_backup_path(store, id))?;
    if after.is_some() != receipt.after_exists {
        return Err(Error::Invalid("备份的 after 快照缺失，已停止恢复".into()));
    }
    let current = read_utf8_if_exists(&script)?;
    if current != after {
        return Err(Error::Invalid(
            "init.d 脚本在本次备份后已有后续编辑，已停止恢复以避免覆盖".into(),
        ));
    }
    let original = read_utf8_if_exists(&original_backup_path(store, id))?;
    if original.is_some() != receipt.original_exists {
        return Err(Error::Invalid("原始脚本备份缺失，已停止恢复".into()));
    }
    create_backup(store, &script, current.as_deref(), original.as_deref())?;
    match original {
        Some(text) => write_atomic(&script, text.as_bytes())?,
        None => {
            if script.exists() {
                fs::remove_file(&script)
                    .map_err(|e| io("restore absent Gradle script", &script, e))?;
            }
        }
    }
    prune_backups(store)?;
    inspect_gradle_at(store, home, home_source, std::env::var_os("PATH"))
}

fn create_backup(
    store: &ConfigStore,
    script: &Path,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<String> {
    let id = unique_id();
    if let Some(text) = before {
        write_atomic(&original_backup_path(store, &id), text.as_bytes())?;
    }
    if let Some(text) = after {
        write_atomic(&after_backup_path(store, &id), text.as_bytes())?;
    }
    let receipt = BackupReceipt {
        script_path: script.to_path_buf(),
        original_exists: before.is_some(),
        after_exists: after.is_some(),
    };
    write_atomic(
        &backup_receipt_path(store, &id),
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(id)
}

fn prune_backups(store: &ConfigStore) -> Result<()> {
    for backup in list_gradle_backups(store)?.into_iter().skip(BACKUP_LIMIT) {
        for path in [
            backup_receipt_path(store, &backup.id),
            original_backup_path(store, &backup.id),
            after_backup_path(store, &backup.id),
        ] {
            if path.exists() {
                fs::remove_file(&path).map_err(|e| io("prune Gradle backup", &path, e))?;
            }
        }
    }
    Ok(())
}

fn directory_size(path: &Path) -> Result<u64> {
    let mut pending = vec![path.to_path_buf()];
    let mut total = 0u64;
    while let Some(directory) = pending.pop() {
        for entry in
            fs::read_dir(&directory).map_err(|e| io("read Gradle caches", &directory, e))?
        {
            let entry = entry.map_err(|e| io("read Gradle cache entry", &directory, e))?;
            let file_type = entry
                .file_type()
                .map_err(|e| io("read Gradle cache metadata", &entry.path(), e))?;
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                total = total.saturating_add(
                    entry
                        .metadata()
                        .map_err(|e| io("size Gradle cache file", &entry.path(), e))?
                        .len(),
                );
            }
        }
    }
    Ok(total)
}

fn find_gradle_in_path(path: Option<OsString>) -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["gradle.bat", "gradle.cmd", "gradle.exe", "gradle"]
    } else {
        &["gradle"]
    };
    for directory in std::env::split_paths(&path?) {
        for name in candidates {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn gradle_version(executable: &Path) -> Result<String> {
    #[cfg(target_os = "windows")]
    let mut command = if matches!(
        executable
            .extension()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "cmd" | "bat"
    ) {
        let mut command = crate::platform::java_command(Path::new("cmd.exe"));
        command.args(["/D", "/S", "/C"]).arg(executable);
        command
    } else {
        crate::platform::java_command(executable)
    };
    #[cfg(not(target_os = "windows"))]
    let mut command = crate::platform::java_command(executable);
    command.arg("--version");
    let output = command
        .output()
        .map_err(|e| io("run gradle --version", executable, e))?;
    if !output.status.success() {
        return Err(Error::Invalid(format!(
            "gradle --version 退出码 {:?}",
            output.status.code()
        )));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("Gradle "))
        .unwrap_or("Gradle")
        .to_string())
}

fn read_utf8_if_exists(path: &Path) -> Result<Option<String>> {
    if !path.exists() {
        return Ok(None);
    }
    let mut file = File::open(path).map_err(|e| io("read Gradle script", path, e))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| io("read Gradle script bytes", path, e))?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|_| Error::Invalid("Gradle 初始化脚本必须是 UTF-8".into()))
}

fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    ensure_parent(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| io("create atomic Gradle temp", parent, e))?;
    temporary
        .write_all(contents)
        .map_err(|e| io("write atomic Gradle temp", parent, e))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|e| io("flush atomic Gradle temp", parent, e))?;
    temporary
        .persist(path)
        .map_err(|e| io("atomically replace Gradle script", path, e.error))?;
    Ok(())
}

fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io("create parent directory", parent, e))?;
    }
    Ok(())
}

pub(super) fn unique_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{}-{nanos}", std::process::id())
}

fn valid_backup_id(value: &str) -> Option<&str> {
    let id = value.strip_prefix("gradle-init-").unwrap_or(value);
    if !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-') {
        Some(id)
    } else {
        None
    }
}

fn backup_receipt_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("gradle-init-{id}.json"))
}

fn original_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("gradle-init-{id}.gradle"))
}

fn after_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("gradle-init-{id}.after.gradle"))
}

// ---------------------------------------------------------------------------
// Gradle multi-version management (v0.5.0 / M15)
// ---------------------------------------------------------------------------
