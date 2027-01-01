//! Unified read-only summary and safe pruning for `<JDECK_HOME>/backups/`.

use crate::{config::ConfigStore, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupEntry {
    pub name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
    pub modified_secs: u64,
    #[serde(default)]
    pub kind: String,
}

pub fn classify_backup(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("maven") || lower.contains("settings.xml") {
        "maven"
    } else if lower.starts_with("gradle") || lower.contains("jdeck-mirrors.gradle") {
        "gradle"
    } else if lower.starts_with("env") || lower.ends_with(".json") {
        "env"
    } else {
        "other"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BackupSummary {
    pub directory: PathBuf,
    pub count: usize,
    pub total_bytes: u64,
    pub entries: Vec<BackupEntry>,
}

fn dir_or_file_size(path: &Path) -> u64 {
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| dir_or_file_size(&entry.path()))
        .sum()
}

pub fn backups_to_pretty_json(summary: &BackupSummary) -> Result<String> {
    Ok(serde_json::to_string_pretty(summary)?)
}

pub fn list_backups(store: &ConfigStore) -> Result<BackupSummary> {
    let dir = store.home().join("backups");
    let mut entries = Vec::new();
    let mut total_bytes = 0u64;
    if dir.is_dir() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            let size_bytes = dir_or_file_size(&path);
            let modified_secs = fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            total_bytes = total_bytes.saturating_add(size_bytes);
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = classify_backup(&name).to_string();
            entries.push(BackupEntry {
                name,
                path,
                size_bytes,
                modified_secs,
                kind,
            });
        }
    }
    entries.sort_by(|a, b| {
        b.modified_secs
            .cmp(&a.modified_secs)
            .then(a.name.cmp(&b.name))
    });
    Ok(BackupSummary {
        directory: dir,
        count: entries.len(),
        total_bytes,
        entries,
    })
}

/// Remove oldest entries beyond `keep`, returning `(removed_count, freed_bytes)`.
/// When `dry_run` is true, nothing is deleted.
pub fn prune_backups(store: &ConfigStore, keep: usize, dry_run: bool) -> Result<(usize, u64)> {
    let summary = list_backups(store)?;
    if summary.entries.len() <= keep {
        return Ok((0, 0));
    }
    let mut removed = 0usize;
    let mut freed = 0u64;
    for entry in &summary.entries[keep..] {
        if !dry_run {
            if entry.path.is_dir() {
                fs::remove_dir_all(&entry.path)?;
            } else if entry.path.is_file() {
                fs::remove_file(&entry.path)?;
            }
        }
        removed += 1;
        freed = freed.saturating_add(entry.size_bytes);
    }
    Ok((removed, freed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_and_prune_backups_respects_keep_and_dry_run() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().to_path_buf());
        let dir = temp.path().join("backups");
        fs::create_dir_all(&dir).unwrap();
        for i in 0..4 {
            fs::write(dir.join(format!("b{i}.json")), format!("content-{i}")).unwrap();
        }
        let summary = list_backups(&store).unwrap();
        assert_eq!(summary.count, 4);
        assert!(summary.total_bytes > 0);

        let (would_remove, _) = prune_backups(&store, 2, true).unwrap();
        assert_eq!(would_remove, 2);
        assert_eq!(list_backups(&store).unwrap().count, 4);

        let (removed, freed) = prune_backups(&store, 2, false).unwrap();
        assert_eq!(removed, 2);
        assert!(freed > 0);
        assert_eq!(list_backups(&store).unwrap().count, 2);
    }

    #[test]
    fn classify_backup_identifies_env_maven_gradle() {
        assert_eq!(classify_backup("maven-settings.xml.bak"), "maven");
        assert_eq!(classify_backup("gradle-init.bak"), "gradle");
        assert_eq!(classify_backup("env-20270101.json"), "env");
        assert_eq!(classify_backup("misc.tmp"), "other");
    }
}
