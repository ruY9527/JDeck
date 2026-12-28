//! Idempotent, reversible zsh/bash profile integration for JDeck shims.
//!
//! Writes only inside a single managed marker block in the target profile
//! files (`~/.zshrc`, `~/.bashrc`). Every install creates a backup snapshot
//! and receipt under `<JDECK_HOME>/backups/`. Uninstall compares before
//! restoring so out-of-band user edits outside the block are preserved.

use crate::{config::ConfigStore, Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const BLOCK_START: &str = "# >>> JDeck managed >>>";
pub const BLOCK_END: &str = "# <<< JDeck managed <<<";
const RECEIPT_FILE: &str = "unix-profile-receipt.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UnixProfileTargetStatus {
    pub shell: String,
    pub path: PathBuf,
    pub exists: bool,
    pub installed: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UnixStatus {
    pub supported: bool,
    pub installed: bool,
    pub targets: Vec<UnixProfileTargetStatus>,
    pub receipt_present: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProfileSnapshot {
    path: PathBuf,
    existed_before: bool,
    before: String,
    after: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UnixReceipt {
    created_at_unix: u64,
    shims_dir: PathBuf,
    backup_path: PathBuf,
    targets: Vec<ProfileSnapshot>,
}

fn receipt_path(store: &ConfigStore) -> PathBuf {
    store.home().join(RECEIPT_FILE)
}

fn unix_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn default_profile_targets(profile_home: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("zsh", profile_home.join(".zshrc")),
        ("bash", profile_home.join(".bashrc")),
    ]
}

fn shell_quote_path(shims_dir: &Path) -> Result<String> {
    let raw = shims_dir
        .to_str()
        .ok_or_else(|| Error::Invalid("Shims path must be valid Unicode".into()))?;
    if raw.contains(['\r', '\n']) {
        return Err(Error::Invalid(
            "Shims path must not contain newlines".into(),
        ));
    }
    let escaped = raw.replace('\'', "'\\''");
    Ok(format!("'{escaped}'"))
}

fn render_block(shims_dir: &Path) -> Result<String> {
    let quoted = shell_quote_path(shims_dir)?;
    Ok(format!(
        "{BLOCK_START}\nexport PATH={quoted}:\"$PATH\"\n{BLOCK_END}\n"
    ))
}

fn find_block(text: &str) -> Result<Option<(usize, usize)>> {
    let start_count = text.matches(BLOCK_START).count();
    let end_count = text.matches(BLOCK_END).count();
    if start_count == 0 && end_count == 0 {
        return Ok(None);
    }
    if start_count != 1 || end_count != 1 {
        return Err(Error::Invalid(
            "JDeck managed block markers in shell profile are duplicated or incomplete".into(),
        ));
    }
    let start = text
        .find(BLOCK_START)
        .ok_or_else(|| Error::Invalid("Missing JDeck block start marker".into()))?;
    let end_marker = text
        .find(BLOCK_END)
        .ok_or_else(|| Error::Invalid("Missing JDeck block end marker".into()))?;
    if end_marker < start {
        return Err(Error::Invalid(
            "JDeck managed block end marker appears before start marker".into(),
        ));
    }
    let mut end = end_marker + BLOCK_END.len();
    if text[end..].starts_with("\r\n") {
        end += 2;
    } else if text[end..].starts_with('\n') {
        end += 1;
    }
    Ok(Some((start, end)))
}

fn apply_block(original: &str, block: &str) -> Result<String> {
    if let Some((start, end)) = find_block(original)? {
        let mut out = String::with_capacity(original.len() + block.len());
        out.push_str(&original[..start]);
        out.push_str(block);
        out.push_str(&original[end..]);
        return Ok(out);
    }
    if original.is_empty() {
        return Ok(block.to_string());
    }
    let mut out = original.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out.push_str(block);
    Ok(out)
}

fn strip_block(text: &str) -> Result<String> {
    let Some((start, end)) = find_block(text)? else {
        return Ok(text.to_string());
    };
    let mut prefix = &text[..start];
    if prefix.ends_with("\r\n\r\n") {
        prefix = &prefix[..prefix.len() - 2];
    } else if prefix.ends_with("\n\n") {
        prefix = &prefix[..prefix.len() - 1];
    }
    let mut out = String::with_capacity(text.len());
    out.push_str(prefix);
    out.push_str(&text[end..]);
    Ok(out)
}

fn atomic_write(path: &Path, content: &str) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::Invalid("Profile path has no parent directory".into()))?;
    fs::create_dir_all(parent)?;
    let temp = parent.join(format!(
        ".jdeck-tmp-{}-{}",
        std::process::id(),
        unix_timestamp()
    ));
    {
        let mut file = fs::File::create(&temp)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&temp, path)?;
    Ok(())
}

pub fn detect(store: &ConfigStore) -> Result<UnixStatus> {
    let supported = cfg!(unix);
    let profile = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    let Some(profile_home) = profile else {
        return Ok(UnixStatus {
            supported,
            receipt_present: receipt_path(store).is_file(),
            ..Default::default()
        });
    };
    detect_at(store, &profile_home)
}

pub fn detect_at(store: &ConfigStore, profile_home: &Path) -> Result<UnixStatus> {
    let mut targets = Vec::new();
    let mut any_installed = false;
    for (shell, path) in default_profile_targets(profile_home) {
        if !path.is_file() {
            targets.push(UnixProfileTargetStatus {
                shell: shell.into(),
                path,
                exists: false,
                installed: false,
                error: None,
            });
            continue;
        }
        match fs::read_to_string(&path).and_then(|text| {
            find_block(&text).map_err(|error| std::io::Error::other(error.to_string()))
        }) {
            Ok(Some(_)) => {
                any_installed = true;
                targets.push(UnixProfileTargetStatus {
                    shell: shell.into(),
                    path,
                    exists: true,
                    installed: true,
                    error: None,
                });
            }
            Ok(None) => targets.push(UnixProfileTargetStatus {
                shell: shell.into(),
                path,
                exists: true,
                installed: false,
                error: None,
            }),
            Err(error) => targets.push(UnixProfileTargetStatus {
                shell: shell.into(),
                path,
                exists: true,
                installed: false,
                error: Some(error.to_string()),
            }),
        }
    }
    Ok(UnixStatus {
        supported: cfg!(unix),
        installed: any_installed,
        targets,
        receipt_present: receipt_path(store).is_file(),
        error: None,
    })
}

/// Install the managed JDeck PATH block into the target Unix shell profiles.
/// Creates a backup JSON under `<JDECK_HOME>/backups/` and writes a receipt.
pub fn install_at(
    store: &ConfigStore,
    profile_home: &Path,
    shims_dir: &Path,
) -> Result<UnixStatus> {
    let block = render_block(shims_dir)?;
    let mut snapshots = Vec::new();
    let mut pending_writes: Vec<(PathBuf, bool, String, String)> = Vec::new();

    for (_shell, path) in default_profile_targets(profile_home) {
        let existed = path.is_file();
        let before = if existed {
            fs::read_to_string(&path)?
        } else {
            String::new()
        };
        let after = apply_block(&before, &block)?;
        if after != before || !existed {
            pending_writes.push((path.clone(), existed, before.clone(), after.clone()));
        }
        snapshots.push(ProfileSnapshot {
            path,
            existed_before: existed,
            before,
            after,
        });
    }

    if pending_writes.is_empty() {
        return detect_at(store, profile_home);
    }

    let backups_dir = store.home().join("backups");
    fs::create_dir_all(&backups_dir)?;
    let backup_path = backups_dir.join(format!("unix-profile-{}.json", unix_timestamp()));
    let receipt = UnixReceipt {
        created_at_unix: unix_timestamp(),
        shims_dir: shims_dir.to_path_buf(),
        backup_path: backup_path.clone(),
        targets: snapshots,
    };
    let encoded = serde_json::to_string_pretty(&receipt)?;
    atomic_write(&backup_path, &encoded)?;

    let mut written: Vec<(PathBuf, bool, String)> = Vec::new();
    for (path, existed, before, after) in pending_writes {
        if let Err(error) = atomic_write(&path, &after) {
            for (rollback_path, was_present, old_content) in written.into_iter().rev() {
                if was_present {
                    let _ = atomic_write(&rollback_path, &old_content);
                } else {
                    let _ = fs::remove_file(&rollback_path);
                }
            }
            return Err(error);
        }
        written.push((path, existed, before));
    }

    atomic_write(&receipt_path(store), &encoded)?;
    detect_at(store, profile_home)
}

/// Remove the managed JDeck block using compare-before-restore semantics.
pub fn uninstall_at(store: &ConfigStore, profile_home: &Path) -> Result<UnixStatus> {
    let receipt_file = receipt_path(store);
    let receipt = if receipt_file.is_file() {
        Some(serde_json::from_slice::<UnixReceipt>(&fs::read(
            &receipt_file,
        )?)?)
    } else {
        None
    };

    for (_shell, path) in default_profile_targets(profile_home) {
        if !path.is_file() {
            continue;
        }
        let current = fs::read_to_string(&path)?;
        if let Some(ref receipt) = receipt {
            if let Some(snap) = receipt.targets.iter().find(|entry| entry.path == path) {
                if current == snap.after {
                    if snap.existed_before {
                        atomic_write(&path, &snap.before)?;
                    } else {
                        fs::remove_file(&path)?;
                    }
                    continue;
                }
            }
        }
        // Out-of-band edit outside the managed block: strip only the JDeck block.
        let stripped = strip_block(&current)?;
        if stripped != current {
            atomic_write(&path, &stripped)?;
        }
    }

    if receipt_file.is_file() {
        fs::remove_file(&receipt_file)?;
    }
    detect_at(store, profile_home)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_is_idempotent_and_restore_preserves_original() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("jdeck");
        let profile = temp.path().join("user");
        let shims = home.join("shims");
        fs::create_dir_all(&profile).unwrap();
        fs::create_dir_all(&shims).unwrap();
        let zshrc = profile.join(".zshrc");
        fs::write(&zshrc, "export FOO=bar\n").unwrap();
        let store = ConfigStore::new(home);

        let first = install_at(&store, &profile, &shims).unwrap();
        assert!(first.installed);
        let content_after_first = fs::read_to_string(&zshrc).unwrap();
        assert!(content_after_first.contains("export FOO=bar"));
        assert!(content_after_first.contains(BLOCK_START));

        // Second install is a no-op.
        let _second = install_at(&store, &profile, &shims).unwrap();
        assert_eq!(fs::read_to_string(&zshrc).unwrap(), content_after_first);

        // Uninstall restores the exact original content and removes newly created .bashrc.
        let after = uninstall_at(&store, &profile).unwrap();
        assert!(!after.installed);
        assert_eq!(fs::read_to_string(&zshrc).unwrap(), "export FOO=bar\n");
        assert!(!profile.join(".bashrc").exists());
    }

    #[test]
    fn uninstall_preserves_user_edits_outside_managed_block() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("jdeck");
        let profile = temp.path().join("user");
        let shims = home.join("shims");
        fs::create_dir_all(&profile).unwrap();
        fs::create_dir_all(&shims).unwrap();
        let zshrc = profile.join(".zshrc");
        fs::write(&zshrc, "export A=1\n").unwrap();
        let store = ConfigStore::new(home);

        install_at(&store, &profile, &shims).unwrap();
        let mut content = fs::read_to_string(&zshrc).unwrap();
        content.push_str("export USER_LATER=2\n");
        fs::write(&zshrc, content).unwrap();

        uninstall_at(&store, &profile).unwrap();
        let final_text = fs::read_to_string(&zshrc).unwrap();
        assert!(final_text.contains("export A=1"));
        assert!(final_text.contains("export USER_LATER=2"));
        assert!(!final_text.contains(BLOCK_START));
    }

    #[test]
    fn corrupted_markers_are_refused() {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("jdeck");
        let profile = temp.path().join("user");
        let shims = home.join("shims");
        fs::create_dir_all(&profile).unwrap();
        fs::create_dir_all(&shims).unwrap();
        let zshrc = profile.join(".zshrc");
        fs::write(&zshrc, format!("{BLOCK_START}\n# broken without end\n")).unwrap();
        let store = ConfigStore::new(home);

        assert!(install_at(&store, &profile, &shims).is_err());
        assert!(uninstall_at(&store, &profile).is_err());
    }
}
