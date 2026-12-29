use super::{
    ensure_parent, inspect_maven, io, read_bytes_if_exists, unique_id, write_atomic, MavenStatus,
};
use crate::{config::ConfigStore, Error, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

pub(super) const BACKUP_LIMIT: usize = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MavenBackup {
    pub id: String,
    pub backup_path: Option<PathBuf>,
    pub original_exists: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub(super) struct BackupReceipt {
    settings_path: PathBuf,
    original_exists: bool,
    after_exists: bool,
}

pub fn list_maven_backups(store: &ConfigStore) -> Result<Vec<MavenBackup>> {
    let mut backups = Vec::new();
    let directory = store.home().join("backups");
    if !directory.is_dir() {
        return Ok(backups);
    }
    for entry in fs::read_dir(&directory).map_err(|e| io("list Maven backups", &directory, e))? {
        let path = entry
            .map_err(|e| io("read Maven backup entry", &directory, e))?
            .path();
        let Some(id) = path
            .file_stem()
            .and_then(OsStr::to_str)
            .and_then(valid_backup_id)
        else {
            continue;
        };
        if path.extension().and_then(OsStr::to_str) != Some("json") {
            continue;
        }
        let receipt: BackupReceipt = serde_json::from_slice(
            &fs::read(&path).map_err(|e| io("read Maven backup receipt", &path, e))?,
        )?;
        let original = original_backup_path(store, id);
        backups.push(MavenBackup {
            backup_path: receipt.original_exists.then_some(original),
            original_exists: receipt.original_exists,
            id: id.to_string(),
        });
    }
    backups.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(backups)
}

pub fn restore_maven_backup(
    store: &ConfigStore,
    profile_home: &Path,
    id: &str,
) -> Result<MavenStatus> {
    let id =
        valid_backup_id(id).ok_or_else(|| Error::Invalid("无效的 Maven 备份 ID".to_string()))?;
    let lock_path = store.home().join("locks").join("maven-settings.lock");
    ensure_parent(&lock_path)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| io("create Maven settings lock", &lock_path, e))?;
    lock.lock_exclusive()
        .map_err(|e| io("lock Maven settings", &lock_path, e))?;
    let result = restore_maven_locked(store, profile_home, id);
    let _ = fs2::FileExt::unlock(&lock);
    result
}

pub(super) fn restore_maven_locked(
    store: &ConfigStore,
    profile_home: &Path,
    id: &str,
) -> Result<MavenStatus> {
    let settings_path = profile_home.join(".m2").join("settings.xml");
    let receipt_path = backup_receipt_path(store, id);
    let receipt: BackupReceipt = serde_json::from_slice(
        &fs::read(&receipt_path).map_err(|e| io("read Maven backup receipt", &receipt_path, e))?,
    )?;
    if receipt.settings_path != settings_path {
        return Err(Error::Invalid(
            "备份属于另一个用户目录，已停止恢复".to_string(),
        ));
    }
    let after_path = after_backup_path(store, id);
    let after = read_bytes_if_exists(&after_path)?;
    if after.is_some() != receipt.after_exists {
        return Err(Error::Invalid(
            "备份的 after 快照缺失，已停止恢复".to_string(),
        ));
    }
    let current = read_bytes_if_exists(&settings_path)?;
    if current != after {
        return Err(Error::Invalid(
            "settings.xml 在本次备份后已有后续编辑，已停止恢复以避免覆盖".to_string(),
        ));
    }
    let original_path = original_backup_path(store, id);
    let original = read_bytes_if_exists(&original_path)?;
    if original.is_some() != receipt.original_exists {
        return Err(Error::Invalid(
            "原始 settings.xml 备份缺失，已停止恢复".to_string(),
        ));
    }
    create_backup(store, &settings_path, current, original.clone())?;
    if let Some(bytes) = original {
        write_atomic(&settings_path, &bytes)?;
    } else if settings_path.exists() {
        fs::remove_file(&settings_path)
            .map_err(|e| io("restore absent Maven settings", &settings_path, e))?;
    }
    prune_backups(store)?;
    inspect_maven(profile_home)
}

pub(super) fn create_backup(
    store: &ConfigStore,
    settings_path: &Path,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
) -> Result<String> {
    let id = unique_id();
    let original_path = original_backup_path(store, &id);
    let after_path = after_backup_path(store, &id);
    if let Some(bytes) = &before {
        write_atomic(&original_path, bytes)?;
    }
    if let Some(bytes) = &after {
        write_atomic(&after_path, bytes)?;
    }
    let receipt = BackupReceipt {
        settings_path: settings_path.to_path_buf(),
        original_exists: before.is_some(),
        after_exists: after.is_some(),
    };
    let bytes = serde_json::to_vec_pretty(&receipt)?;
    write_atomic(&backup_receipt_path(store, &id), &bytes)?;
    Ok(id)
}

pub(super) fn prune_backups(store: &ConfigStore) -> Result<()> {
    let backups = list_maven_backups(store)?;
    for backup in backups.into_iter().skip(BACKUP_LIMIT) {
        for path in [
            backup_receipt_path(store, &backup.id),
            original_backup_path(store, &backup.id),
            after_backup_path(store, &backup.id),
        ] {
            if path.exists() {
                fs::remove_file(&path).map_err(|e| io("prune Maven backup", &path, e))?;
            }
        }
    }
    Ok(())
}

pub(super) fn valid_backup_id(value: &str) -> Option<&str> {
    let id = value.strip_prefix("maven-settings-").unwrap_or(value);
    if !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-') {
        Some(id)
    } else {
        None
    }
}

pub(super) fn backup_receipt_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.json"))
}

pub(super) fn original_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.xml"))
}

pub(super) fn after_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.after.xml"))
}
