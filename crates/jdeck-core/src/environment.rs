//! User environment edits with exact backups and compare-before-restore protection.
use crate::{config::ConfigStore, Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(target_os = "windows")]
#[path = "environment/windows.rs"]
mod backend;
#[cfg(target_os = "macos")]
#[path = "environment/macos.rs"]
mod backend;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
#[path = "environment/unsupported.rs"]
mod backend;
pub(crate) use backend::{create_directory_link, remove_directory_link};

const START: &str = "# >>> JDeck initialize >>>";
const END: &str = "# <<< JDeck initialize <<<";
#[cfg(any(target_os = "macos", test))]
mod shell;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RegistryValue {
    pub kind: u32,
    pub bytes: Vec<u8>,
}

impl RegistryValue {
    pub fn text(&self) -> Result<String> {
        if ![1, 2].contains(&self.kind) || self.bytes.len() % 2 != 0 {
            return Err(Error::Invalid(
                "Environment value is not a valid registry string".into(),
            ));
        }
        let mut units: Vec<u16> = self
            .bytes
            .chunks_exact(2)
            .map(|v| u16::from_le_bytes([v[0], v[1]]))
            .collect();
        while units.last() == Some(&0) {
            units.pop();
        }
        String::from_utf16(&units)
            .map_err(|_| Error::Invalid("Environment value contains invalid UTF-16".into()))
    }
    pub fn string(text: &str, kind: u32) -> Self {
        Self {
            kind,
            bytes: text
                .encode_utf16()
                .chain(Some(0))
                .flat_map(u16::to_le_bytes)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShellFile {
    pub path: PathBuf,
    pub contents: Option<Vec<u8>>,
    pub unix_mode: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "platform", rename_all = "lowercase")]
pub enum EnvironmentState {
    Windows {
        path: Option<RegistryValue>,
        java_home: Option<RegistryValue>,
    },
    Macos {
        files: Vec<ShellFile>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentReceipt {
    pub changed: bool,
    pub backup_path: Option<PathBuf>,
    pub warnings: Vec<String>,
}

pub fn snapshot(profile_home: &Path) -> Result<EnvironmentState> {
    backend::read(profile_home)
}

pub fn backups(store: &ConfigStore) -> Result<Vec<PathBuf>> {
    let directory = store.home().join("backups");
    if !directory.exists() {
        return Ok(vec![]);
    }
    let mut paths = vec![];
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if entry.file_type()?.is_file()
            && name.starts_with("environment-")
            && name.ends_with(".json")
        {
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths.reverse();
    Ok(paths)
}

#[derive(Serialize, Deserialize)]
struct Backup {
    schema_version: u32,
    profile_home: PathBuf,
    before: EnvironmentState,
    after: EnvironmentState,
}

pub(crate) fn install_locked(
    store: &ConfigStore,
    profile_home: &Path,
    sync_java_home: bool,
) -> Result<EnvironmentReceipt> {
    if !profile_home.is_absolute() {
        return Err(Error::Invalid("Profile home must be absolute".into()));
    }
    let before = backend::read(profile_home)?;
    let after = backend::desired(&before, store.home(), sync_java_home)?;
    if before == after {
        return Ok(EnvironmentReceipt {
            changed: false,
            backup_path: None,
            warnings: vec![],
        });
    }
    let backup = Backup {
        schema_version: 1,
        profile_home: profile_home.into(),
        before: before.clone(),
        after: after.clone(),
    };
    let backup_path = save_backup(store, &backup)?;
    if let Err(error) = backend::write(&after) {
        return match backend::write(&before) {
            Ok(()) => Err(error),
            Err(rollback) => Err(Error::Invalid(format!(
                "Environment update failed: {error}; rollback failed: {rollback}. Backup: {}",
                backup_path.display()
            ))),
        };
    }
    #[cfg(target_os = "windows")]
    let warnings = backend::broadcast()
        .err()
        .map(|e| {
            vec![format!(
                "Environment saved; WM_SETTINGCHANGE notification failed: {e}"
            )]
        })
        .unwrap_or_default();
    #[cfg(not(target_os = "windows"))]
    let warnings = vec!["Initial shell setup applies to new shells, or source the updated shell profile once; subsequent JDK switches need no shell restart".into()];
    Ok(EnvironmentReceipt {
        changed: true,
        backup_path: Some(backup_path),
        warnings,
    })
}

pub fn restore(store: &ConfigStore, backup_path: &Path) -> Result<()> {
    let _lock = crate::shims::operation_lock(store)?;
    restore_locked(store, backup_path)
}

pub(crate) fn restore_locked(store: &ConfigStore, backup_path: &Path) -> Result<()> {
    let backups = store.home().join("backups").canonicalize()?;
    let actual = backup_path.canonicalize()?;
    if actual.parent() != Some(backups.as_path()) {
        return Err(Error::Invalid(
            "Backup must be inside JDeck's backups directory".into(),
        ));
    }
    let backup: Backup = serde_json::from_slice(&fs::read(actual)?)?;
    if backup.schema_version != 1 {
        return Err(Error::Invalid(
            "Unsupported environment backup schema".into(),
        ));
    }
    validate_state(&backup.before, &backup.profile_home)?;
    validate_state(&backup.after, &backup.profile_home)?;
    let current = backend::read(&backup.profile_home)?;
    restore_if_unchanged(&backup.before, &backup.after, &current, backend::write)?;
    #[cfg(target_os = "windows")]
    backend::broadcast()?;
    Ok(())
}

fn restore_if_unchanged(
    before: &EnvironmentState,
    after: &EnvironmentState,
    current: &EnvironmentState,
    write: impl FnOnce(&EnvironmentState) -> Result<()>,
) -> Result<()> {
    if current == before {
        return Ok(());
    }
    if current != after {
        return Err(Error::Invalid("Environment changed since installation; refusing to overwrite newer user edits. Merge the backup manually".into()));
    }
    write(before)
}

fn save_backup(store: &ConfigStore, backup: &Backup) -> Result<PathBuf> {
    let directory = store.home().join("backups");
    fs::create_dir_all(&directory)?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Error::Invalid(e.to_string()))?
        .as_nanos();
    let path = directory.join(format!("environment-{}-{stamp}.json", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    file.write_all(&serde_json::to_vec_pretty(backup)?)?;
    file.sync_all()?;
    Ok(path)
}

fn validate_state(state: &EnvironmentState, profile_home: &Path) -> Result<()> {
    match state {
        EnvironmentState::Windows { path, java_home } => {
            for value in [path, java_home].into_iter().flatten() {
                value.text()?;
            }
        }
        EnvironmentState::Macos { files } => {
            if !profile_home.is_absolute()
                || files.len() != 2
                || files[0].path != profile_home.join(".zshrc")
                || files[1].path != profile_home.join(".bash_profile")
            {
                return Err(Error::Invalid("Shell backup has unexpected paths".into()));
            }
        }
    }
    Ok(())
}

/// Preserve all unrelated entries (including expandable strings) verbatim.
pub fn prepend_windows_path(original: &str, shims: &str) -> Result<String> {
    if shims.contains([';', '"', '\0']) {
        return Err(Error::Invalid(
            "Shim path cannot be represented safely in Windows PATH".into(),
        ));
    }
    let mut entries = vec![];
    let mut start = 0;
    let mut quoted = false;
    for (offset, ch) in original.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        }
        if ch == ';' && !quoted {
            entries.push(&original[start..offset]);
            start = offset + 1;
        }
    }
    if quoted {
        return Err(Error::Invalid(
            "User PATH contains an unmatched quote; repair it manually".into(),
        ));
    }
    if !original.is_empty() {
        entries.push(&original[start..]);
    }
    let key = windows_path_key(shims);
    let mut result = shims.to_owned();
    for entry in entries {
        if windows_path_key(entry) != key {
            result.push(';');
            result.push_str(entry);
        }
    }
    if result.encode_utf16().count() >= 32767 {
        return Err(Error::Invalid(
            "Updated PATH exceeds Windows environment variable length limit".into(),
        ));
    }
    Ok(result)
}

fn windows_path_key(value: &str) -> String {
    let mut value = value.trim().trim_matches('"').replace('/', "\\");
    // Expand only for comparison; original registry text is never expanded on write.
    let mut offset = 0;
    while let Some(start) = value[offset..].find('%').map(|n| offset + n) {
        let Some(end) = value[start + 1..].find('%').map(|n| start + 1 + n) else {
            break;
        };
        if let Some(replacement) = std::env::var_os(&value[start + 1..end]) {
            let replacement = replacement.to_string_lossy();
            value.replace_range(start..=end, &replacement);
            offset = start + replacement.len();
        } else {
            offset = end + 1;
        }
    }
    value.trim_end_matches('\\').to_lowercase()
}

fn shell_quote(path: &Path) -> Result<String> {
    let text = path
        .to_str()
        .ok_or_else(|| Error::Invalid("Shell path is not UTF-8".into()))?;
    if text.contains(['\n', '\r', '\0']) {
        return Err(Error::Invalid(
            "Shell path contains a control character".into(),
        ));
    }
    Ok(format!("'{}'", text.replace('\'', "'\\''")))
}

/// Replace/remove only a well-formed owned block, preserving all surrounding text.
pub fn edit_shell_block(
    original: &str,
    jdeck_home: Option<&Path>,
    sync_java_home: bool,
) -> Result<String> {
    let newline = if original.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut begin = None;
    let mut end = None;
    let mut offset = 0;
    for line in original.split_inclusive('\n') {
        let marker = line.trim_end_matches(['\r', '\n']);
        if marker == START {
            if begin.is_some() || end.is_some() {
                return Err(Error::Invalid("Duplicate JDeck shell marker".into()));
            }
            begin = Some(offset);
        }
        if marker == END {
            if begin.is_none() || end.is_some() {
                return Err(Error::Invalid("Unbalanced JDeck shell markers".into()));
            }
            end = Some(offset + line.len());
        }
        offset += line.len();
    }
    if begin.is_some() != end.is_some() {
        return Err(Error::Invalid("Unbalanced JDeck shell markers".into()));
    }
    let block = if let Some(home) = jdeck_home {
        let mut block = format!(
            "{START}{newline}export PATH={}:\"$PATH\"{newline}",
            shell_quote(&home.join("shims"))?
        );
        if sync_java_home {
            block.push_str(&format!(
                "export JAVA_HOME={}{newline}",
                shell_quote(&home.join("current"))?
            ));
        }
        block.push_str(&format!("{END}{newline}"));
        block
    } else {
        String::new()
    };
    if let (Some(begin), Some(end)) = (begin, end) {
        Ok(format!(
            "{}{}{}",
            &original[..begin],
            block,
            &original[end..]
        ))
    } else if block.is_empty() {
        Ok(original.into())
    } else {
        let separator = if original.is_empty() || original.ends_with('\n') {
            ""
        } else {
            newline
        };
        Ok(format!("{original}{separator}{block}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_files_backup_restore_and_external_edit_protection() {
        let temp = tempfile::tempdir().unwrap();
        let profile = temp.path().join("profile");
        fs::create_dir(&profile).unwrap();
        fs::write(profile.join(".zshrc"), "# original\nexport EDITOR=vim\n").unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        let before = shell::read(&profile).unwrap();
        let after = shell::desired(&before, store.home(), true).unwrap();
        let backup = Backup {
            schema_version: 1,
            profile_home: profile.clone(),
            before: before.clone(),
            after: after.clone(),
        };
        let backup_path = save_backup(&store, &backup).unwrap();
        assert!(backup_path.is_file());
        let saved: Backup = serde_json::from_slice(&fs::read(&backup_path).unwrap()).unwrap();
        assert_eq!(saved.before, before);
        shell::write(&after).unwrap();
        assert_eq!(shell::read(&profile).unwrap(), after);
        assert_eq!(shell::desired(&after, store.home(), true).unwrap(), after);
        restore_if_unchanged(
            &before,
            &after,
            &shell::read(&profile).unwrap(),
            shell::write,
        )
        .unwrap();
        assert_eq!(shell::read(&profile).unwrap(), before);
        assert!(!profile.join(".bash_profile").exists());
        restore_if_unchanged(&before, &after, &before, |_| {
            panic!("An already restored environment must not be rewritten")
        })
        .unwrap();
        shell::write(&after).unwrap();
        fs::write(profile.join(".zshrc"), "# newer user edits\n").unwrap();
        let edited = shell::read(&profile).unwrap();
        assert!(restore_if_unchanged(&before, &after, &edited, shell::write).is_err());
        assert_eq!(shell::read(&profile).unwrap(), edited);
        assert!(restore(&store, &profile.join(".zshrc")).is_err());
    }

    #[test]
    fn windows_path_edits_are_idempotent_and_preserve_other_entries() {
        let original = r#"%JAVA_HOME%\bin;"C:\Tools;WithSemicolon";c:\jdeck\shims\;C:\other\bin"#;
        let path = prepend_windows_path(original, r"C:\JDeck\shims").unwrap();
        assert_eq!(
            path,
            r#"C:\JDeck\shims;%JAVA_HOME%\bin;"C:\Tools;WithSemicolon";C:\other\bin"#
        );
        assert_eq!(
            prepend_windows_path(&path, r"C:\JDeck\shims").unwrap(),
            path
        );
        assert!(prepend_windows_path("\"unclosed", r"C:\JDeck\shims").is_err());
        assert!(prepend_windows_path("existing", "C:\\bad;path").is_err());
    }

    #[test]
    fn shell_block_is_idempotent_removable_and_quotes_paths() {
        let original = "# user settings\r\nexport EDITOR=vim\r\n";
        let home = Path::new("/Users/demo/it's a home/.jdeck");
        let once = edit_shell_block(original, Some(home), true).unwrap();
        assert_eq!(edit_shell_block(&once, Some(home), true).unwrap(), once);
        assert!(once.contains("it'\\''s a home"));
        assert!(once.contains("JAVA_HOME="));
        assert_eq!(edit_shell_block(&once, None, false).unwrap(), original);
        assert!(!edit_shell_block(&once, Some(home), false)
            .unwrap()
            .contains("JAVA_HOME="));
        assert!(edit_shell_block(&format!("{START}\nno end"), Some(home), false).is_err());
        assert!(edit_shell_block(
            &format!("{START}\n{END}\n{START}\n{END}\n"),
            Some(home),
            false
        )
        .is_err());
    }

    #[test]
    fn registry_strings_preserve_utf16_and_reject_non_strings() {
        let value = RegistryValue::string("C:\\用户\\Java", 2);
        assert_eq!(value.text().unwrap(), "C:\\用户\\Java");
        assert_eq!(value.kind, 2);
        assert!(RegistryValue {
            kind: 4,
            bytes: vec![0; 4]
        }
        .text()
        .is_err());
    }
}
