//! Native Windows CMD AutoRun integration.
//!
//! A new ordinary CMD inherits `Machine PATH + User PATH`. When the machine PATH
//! hard-codes a JDK `bin`, no user-scope PATH edit can win. This module installs a
//! user-scope `HKCU\Software\Microsoft\Command Processor\AutoRun` hook that calls a
//! JDeck-managed script, which prepends `<JDECK_HOME>\shims` to the *process* PATH.
//! No elevation, no HKLM write, no user PATH rewrite.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[cfg(windows)]
const HOOK_NAME: &str = "jdeck-cmd-init.cmd";
#[cfg(windows)]
const RECEIPT_NAME: &str = "cmd-integration-receipt.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct CmdStatus {
    pub machine_path_conflicts: Vec<String>,
    pub user_path_has_shims: bool,
    pub cmd_autorun_installed: bool,
    pub cmd_autorun_other_profile: Option<String>,
}

#[cfg(windows)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct CmdReceipt {
    schema_version: u32,
    profile: PathBuf,
    before: Option<crate::environment::RegistryValue>,
    after: Option<crate::environment::RegistryValue>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallOutcome {
    pub changed: bool,
    pub backup_path: Option<PathBuf>,
    pub warnings: Vec<String>,
}

/// Split a Windows PATH-like string on unquoted semicolons, preserving other text.
fn split_entries(text: &str) -> Vec<&str> {
    let mut entries = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    for (offset, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        }
        if ch == ';' && !quoted {
            entries.push(text[start..offset].trim());
            start = offset + 1;
        }
    }
    if !text.is_empty() {
        entries.push(text[start..].trim());
    }
    entries
}

fn normalized_entry(entry: &str) -> String {
    entry
        .trim()
        .trim_matches('"')
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// A directory is a Java hijack candidate when it is a JDK/JRE `bin` directory or
/// the Oracle `javapath` shim directory that Windows installers place in Machine PATH.
fn looks_like_java_bin(entry: &str) -> bool {
    let value = normalized_entry(entry);
    if value.contains("\\oracle\\java\\javapath") {
        return true;
    }
    if !(value.ends_with("\\bin") || value.ends_with("\\jre\\bin")) {
        return false;
    }
    [
        "jdk",
        "jre",
        "java",
        "javapath",
        "temurin",
        "zulu",
        "corretto",
        "liberica",
        "graalvm",
        "semeru",
        "adoptium",
        "adoptopenjdk",
        "openjdk",
        "microsoft",
    ]
    .iter()
    .any(|needle| value.contains(needle))
}

/// Pure detector, shared by the HKLM reader and its unit tests.
pub fn detect_conflicts_from_text(text: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    split_entries(text)
        .into_iter()
        .filter(|entry| !entry.is_empty() && looks_like_java_bin(entry))
        .filter(|entry| seen.insert(normalized_entry(entry)))
        .map(|entry| entry.trim_matches('"').to_owned())
        .collect()
}

#[cfg(windows)]
fn hook_path(home: &Path) -> crate::Result<String> {
    let path = home.join(HOOK_NAME);
    let text = path
        .to_str()
        .ok_or_else(|| crate::Error::Invalid("JDeck home is not Unicode".into()))?;
    if text.contains(['"', '%', '!', '\r', '\n', '\0']) {
        return Err(crate::Error::Invalid(format!(
            "JDeck home cannot be represented safely in a CMD startup command: {text}"
        )));
    }
    Ok(text.to_owned())
}

/// The managed script never embeds the home path; `%~dp0` resolves it at runtime.
#[cfg(windows)]
fn hook_contents(home: &Path) -> crate::Result<String> {
    let shims = home.join("shims");
    let shims_text = shims
        .to_str()
        .ok_or_else(|| crate::Error::Invalid("Shim path is not Unicode".into()))?;
    let prefix_length = shims_text.encode_utf16().count() + 1; // + trailing ';'
    Ok([
        "@rem Managed by JDeck - CMD PATH only",
        "@if not exist \"%~dp0shims\\java.exe\" exit /b 0",
        &format!("@if /I \"%PATH:~0,{prefix_length}%\"==\"%~dp0shims;\" exit /b 0"),
        "@set \"PATH=%~dp0shims;%PATH%\"",
        "",
    ]
    .join("\r\n"))
}

#[cfg(windows)]
fn append_entry(before: Option<&str>, hook: &str) -> String {
    let entry = format!("if exist \"{hook}\" call \"{hook}\"");
    match before {
        Some(text) if !text.trim().is_empty() => format!("{text} & {entry}"),
        _ => entry,
    }
}

/// Strip any previously installed JDeck hook when the user asks to retarget.
#[cfg(windows)]
fn without_jdeck_hooks(text: &str) -> String {
    text.split(" & ")
        .filter(|segment| !segment.to_lowercase().contains(HOOK_NAME))
        .collect::<Vec<_>>()
        .join(" & ")
}

#[cfg(windows)]
fn find_hook_path(text: &str) -> Option<String> {
    let mut search = 0;
    while let Some(offset) = text[search..].find(HOOK_NAME) {
        let at = search + offset;
        if let Some(start) = text[..at].rfind('"') {
            if let Some(rel_end) = text[at..].find('"') {
                let path = &text[start + 1..at + rel_end];
                if path.to_lowercase().ends_with(HOOK_NAME) {
                    return Some(path.to_owned());
                }
            }
        }
        search = at + HOOK_NAME.len();
    }
    None
}

#[cfg(windows)]
fn same_path(a: &Path, b: &Path) -> bool {
    crate::model::platform_path_key(a) == crate::model::platform_path_key(b)
}

#[cfg(windows)]
fn stamp() -> crate::Result<String> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| crate::Error::Invalid(e.to_string()))?
        .as_nanos()
        .to_string())
}

#[cfg(all(test, windows))]
mod pure_tests {
    use super::*;

    #[test]
    fn detects_machine_java_conflicts_without_touching_the_registry() {
        let text = concat!(
            r#"D:\software_env\jdk21\bin;"#,
            r#"C:\Windows\system32;C:\Program Files\Eclipse Adoptium\jdk-21\bin;"#,
            r#"D:\software_env\jdk21\jre\bin;C:\Program Files\Oracle\Java\javapath;C:\tools"#
        );
        let conflicts = detect_conflicts_from_text(text);
        assert_eq!(conflicts.len(), 4);
        assert!(conflicts.iter().any(|v| v == r"D:\software_env\jdk21\bin"));
        assert!(conflicts.iter().any(|v| v.ends_with(r"jre\bin")));
        assert!(conflicts
            .iter()
            .any(|v| v.to_lowercase().contains(r"oracle\java\javapath")));
        assert!(conflicts.iter().all(|v| !v.contains("system32")));
        assert!(detect_conflicts_from_text(r"C:\Windows\system32;C:\tools").is_empty());
    }

    #[test]
    fn hook_script_prepends_shims_once_and_uses_runtime_location() {
        let home = Path::new(r"C:\Users\demo\.jdeck");
        let script = hook_contents(home).unwrap();
        let expected = home.join("shims").to_str().unwrap().encode_utf16().count() + 1;
        assert!(script.contains(&format!(r#""%PATH:~0,{expected}%""#)));
        assert!(script.contains("@set \"PATH=%~dp0shims;%PATH%\""));
        assert!(!script.contains(r"C:\Users\demo"));
        assert!(script.ends_with("\r\n"));
    }

    #[test]
    fn rejects_paths_that_cannot_be_quoted_safely_in_cmd() {
        let bad = [
            r"C:\bad%path",
            "C:\\bad\"path",
            "C:\\bad!path",
            "C:\\bad\npath",
        ];
        for value in bad {
            assert!(hook_path(Path::new(value)).is_err(), "{value}");
        }
        assert!(hook_path(Path::new(r"C:\Program Files\JDeck")).is_ok());
    }

    #[test]
    fn append_and_retarget_keep_user_commands_and_drop_only_our_hook() {
        let hook = r"C:\JDeck\jdeck-cmd-init.cmd";
        assert_eq!(
            append_entry(None, hook),
            format!(r#"if exist "{hook}" call "{hook}""#)
        );
        let original = r"echo hello";
        let installed = append_entry(Some(original), hook);
        assert!(installed.starts_with(original));
        assert!(installed.contains(" & if exist "));
        assert_eq!(find_hook_path(&installed).as_deref(), Some(hook));
        let retargeted = append_entry(Some(&without_jdeck_hooks(&installed)), hook);
        assert_eq!(retargeted.matches(HOOK_NAME).count(), 2); // two occurrences in one entry
        assert!(retargeted.starts_with(original));
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::{config::ConfigStore, environment::RegistryValue, shims, Error, Result};
    use fs2::FileExt;
    use std::{
        fs::{self, OpenOptions},
        io::Write,
    };
    use winreg::{
        enums::{
            HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_EXPAND_SZ, REG_SZ,
        },
        RegKey, RegValue,
    };

    const COMMAND_PROCESSOR: &str = "Software\\Microsoft\\Command Processor";
    const USER_ENVIRONMENT: &str = "Environment";
    const MACHINE_ENVIRONMENT: &str =
        "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment";

    fn open_key_readonly(root: winreg::HKEY, path: &str) -> Result<RegKey> {
        RegKey::predef(root).open_subkey(path).map_err(Into::into)
    }

    fn open_key_writable(root: winreg::HKEY, path: &str, create: bool) -> Result<RegKey> {
        // winreg 0.55's open_subkey() is KEY_READ-only. The Command Processor key
        // normally already exists (e.g. an Anaconda/other AutoRun hook), so a
        // read-only handle would make set_raw_value fail with ERROR_ACCESS_DENIED
        // (os error 5). Request write access only for install/remove mutations.
        match RegKey::predef(root).open_subkey_with_flags(path, KEY_READ | KEY_SET_VALUE) {
            Ok(key) => Ok(key),
            Err(error) if create && error.kind() == std::io::ErrorKind::NotFound => {
                RegKey::predef(root)
                    .create_subkey(path)
                    .map(|(key, _)| key)
                    .map_err(Into::into)
            }
            Err(error) => Err(error.into()),
        }
    }

    fn read_value(key: &RegKey, name: &str) -> Result<Option<RegistryValue>> {
        match key.get_raw_value(name) {
            Ok(value) => {
                let value = RegistryValue {
                    kind: value.vtype as u32,
                    bytes: value.bytes,
                };
                value.text()?;
                Ok(Some(value))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn write_value(key: &RegKey, name: &str, value: &Option<RegistryValue>) -> Result<()> {
        match value {
            Some(value) => {
                let vtype = match value.kind {
                    1 => REG_SZ,
                    2 => REG_EXPAND_SZ,
                    _ => return Err(Error::Invalid("Unsupported registry string type".into())),
                };
                key.set_raw_value(
                    name,
                    &RegValue {
                        bytes: value.bytes.clone(),
                        vtype,
                    },
                )?;
            }
            None => match key.delete_value(name) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => return Err(error.into()),
            },
        }
        Ok(())
    }

    fn text_of(value: &Option<RegistryValue>) -> Result<Option<String>> {
        value.as_ref().map(|value| value.text()).transpose()
    }

    fn cmd_lock(store: &ConfigStore) -> Result<fs::File> {
        fs::create_dir_all(store.home())?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(store.home().join("cmd-integration.lock"))?;
        file.lock_exclusive()?;
        Ok(file)
    }

    fn read_receipt(home: &Path) -> Result<Option<CmdReceipt>> {
        let path = home.join(RECEIPT_NAME);
        if !path.is_file() {
            return Ok(None);
        }
        let receipt: CmdReceipt = serde_json::from_slice(&fs::read(path)?)?;
        if receipt.schema_version != 1 || !same_path(&receipt.profile, home) {
            return Err(Error::Invalid(format!(
                "Unrecognized CMD integration receipt for {}",
                home.display()
            )));
        }
        Ok(Some(receipt))
    }

    fn save_backup(home: &Path, receipt: &CmdReceipt) -> Result<PathBuf> {
        let directory = home.join("backups");
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!("cmd-autorun-{}.json", stamp()?));
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)?;
        file.write_all(&serde_json::to_vec_pretty(receipt)?)?;
        file.sync_all()?;
        Ok(path)
    }

    fn machine_conflicts() -> Vec<String> {
        let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey(MACHINE_ENVIRONMENT) else {
            return vec![];
        };
        let Ok(value) = read_value(&key, "Path") else {
            return vec![];
        };
        text_of(&value)
            .map(|text| detect_conflicts_from_text(text.as_deref().unwrap_or("")))
            .unwrap_or_default()
    }

    fn user_path_has_shims(store: &ConfigStore) -> Result<bool> {
        let key = match open_key_readonly(HKEY_CURRENT_USER, USER_ENVIRONMENT) {
            Ok(key) => key,
            Err(crate::Error::Io(source)) if source.kind() == std::io::ErrorKind::NotFound => {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        let text = text_of(&read_value(&key, "Path")?)?;
        let shims = store.home().join("shims");
        Ok(text
            .as_deref()
            .into_iter()
            .flat_map(split_entries)
            .filter(|entry| !entry.is_empty())
            .any(|entry| {
                crate::model::platform_path_key(Path::new(entry.trim_matches('"')))
                    == crate::model::platform_path_key(&shims)
            }))
    }

    pub fn detect_in_key(store: &ConfigStore, key: &RegKey) -> Result<CmdStatus> {
        let current = read_value(key, "AutoRun")?;
        let text = text_of(&current)?;
        let hook = hook_path(store.home())?;
        let installed = text
            .as_ref()
            .is_some_and(|value| value.to_lowercase().contains(&hook.to_lowercase()));
        let other_profile = if installed {
            None
        } else {
            find_hook_path(text.as_deref().unwrap_or("")).map(|path| {
                Path::new(&path)
                    .parent()
                    .map(|parent| parent.to_string_lossy().into_owned())
                    .unwrap_or(path)
            })
        };
        Ok(CmdStatus {
            machine_path_conflicts: machine_conflicts(),
            user_path_has_shims: user_path_has_shims(store)?,
            cmd_autorun_installed: installed,
            cmd_autorun_other_profile: other_profile,
        })
    }

    pub fn detect(store: &ConfigStore) -> Result<CmdStatus> {
        match open_key_readonly(HKEY_CURRENT_USER, COMMAND_PROCESSOR) {
            Ok(key) => detect_in_key(store, &key),
            // A fresh Windows profile may have no Command Processor key at all.
            // That means "not installed", not a failed status query.
            Err(crate::Error::Io(source)) if source.kind() == std::io::ErrorKind::NotFound => {
                Ok(CmdStatus {
                    machine_path_conflicts: machine_conflicts(),
                    user_path_has_shims: user_path_has_shims(store)?,
                    ..CmdStatus::default()
                })
            }
            Err(error) => Err(error),
        }
    }

    /// Read HKLM Machine PATH conflicts and the user CMD hook without requiring
    /// a ConfigStore; used by the Doctor report, which inspects system state only.
    pub fn detect_global_for_doctor() -> CmdStatus {
        let conflicts = machine_conflicts();
        let installed = CmdStatus {
            machine_path_conflicts: conflicts,
            ..CmdStatus::default()
        };
        let key = open_key_readonly(HKEY_CURRENT_USER, COMMAND_PROCESSOR);
        match key.and_then(|key| {
            let value = read_value(&key, "AutoRun")?;
            let text = text_of(&value)?;
            Ok(text
                .as_deref()
                .is_some_and(|value| value.to_lowercase().contains(HOOK_NAME)))
        }) {
            Ok(installed_hook) => CmdStatus {
                cmd_autorun_installed: installed_hook,
                ..installed
            },
            Err(_) => installed,
        }
    }

    fn install_in_key(
        store: &ConfigStore,
        shim_source: &Path,
        replace_other: bool,
        key: &RegKey,
    ) -> Result<InstallOutcome> {
        let _lock = cmd_lock(store)?;
        let home = store.home();
        if !home.is_absolute() {
            return Err(Error::Invalid("JDeck home must be absolute".into()));
        }
        let deployment = shims::deploy(store, shim_source)?;
        let hook = hook_path(home)?;
        let contents = hook_contents(home)?;
        match fs::read_to_string(home.join(HOOK_NAME)) {
            Ok(existing) if existing != contents => {
                return Err(Error::Invalid(format!(
                    "Existing {} is not JDeck's managed template. No changes made.",
                    HOOK_NAME
                )))
            }
            Ok(_) => (),
            Err(_) => fs::write(home.join(HOOK_NAME), contents.as_bytes())?,
        }

        let before = read_value(key, "AutoRun")?;
        let before_text = text_of(&before)?;
        if let Some(receipt) = read_receipt(home)? {
            if before == receipt.after {
                return Ok(InstallOutcome {
                    changed: false,
                    backup_path: None,
                    warnings: deployment.warnings,
                });
            }
            if before != receipt.before {
                return Err(Error::Invalid(
                    "CMD AutoRun changed since the previous JDeck setup; refusing to overwrite later edits".into(),
                ));
            }
        }
        if let Some(other) = find_hook_path(before_text.as_deref().unwrap_or("")) {
            if !other.eq_ignore_ascii_case(&hook) && !replace_other {
                return Err(Error::Invalid(format!(
                    "CMD AutoRun points to another JDeck profile ({other}). Remove that integration or update it to the current directory first."
                )));
            }
        }

        let base = if replace_other {
            without_jdeck_hooks(before_text.as_deref().unwrap_or(""))
        } else {
            before_text.clone().unwrap_or_default()
        };
        let after_text = append_entry(Some(base.trim()), &hook);
        let kind = before.as_ref().map(|value| value.kind).unwrap_or(2);
        let after = Some(RegistryValue::string(&after_text, kind));

        if read_value(key, "AutoRun")? != before {
            return Err(Error::Invalid(
                "CMD AutoRun changed while preparing setup. No changes made.".into(),
            ));
        }
        let receipt = CmdReceipt {
            schema_version: 1,
            profile: home.into(),
            before: before.clone(),
            after: after.clone(),
        };
        let backup_path = save_backup(home, &receipt)?;
        write_value(key, "AutoRun", &after)?;
        if read_value(key, "AutoRun")? != after {
            return Err(Error::Invalid(
                "CMD AutoRun verification failed. Inspect the saved backup before retrying.".into(),
            ));
        }
        // Only persist the active receipt after the registry write and read-back succeed,
        // so a failed write never leaves a stale receipt claiming installation succeeded.
        fs::write(
            home.join(RECEIPT_NAME),
            serde_json::to_vec_pretty(&receipt)?,
        )?;
        Ok(InstallOutcome {
            changed: true,
            backup_path: Some(backup_path),
            warnings: deployment.warnings,
        })
    }

    pub fn install(
        store: &ConfigStore,
        shim_source: &Path,
        replace_other: bool,
    ) -> Result<InstallOutcome> {
        let key = open_key_writable(HKEY_CURRENT_USER, COMMAND_PROCESSOR, true)?;
        install_in_key(store, shim_source, replace_other, &key)
    }

    fn remove_in_key(store: &ConfigStore, key: &RegKey) -> Result<()> {
        let _lock = cmd_lock(store)?;
        let Some(receipt) = read_receipt(store.home())? else {
            return Err(Error::Invalid(
                "No JDeck CMD integration receipt exists in this profile".into(),
            ));
        };
        let current = read_value(key, "AutoRun")?;
        if current == receipt.before {
            return Ok(()); // already removed
        }
        if current != receipt.after {
            return Err(Error::Invalid(
                "CMD AutoRun changed since setup; refusing to overwrite later edits".into(),
            ));
        }
        write_value(key, "AutoRun", &receipt.before)?;
        if read_value(key, "AutoRun")? != receipt.before {
            return Err(Error::Invalid(
                "CMD AutoRun restore verification failed".into(),
            ));
        }
        Ok(())
    }

    pub fn remove(store: &ConfigStore) -> Result<()> {
        let key = open_key_writable(HKEY_CURRENT_USER, COMMAND_PROCESSOR, false)?;
        remove_in_key(store, &key)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        struct IsolatedKey {
            key: RegKey,
            name: String,
        }
        impl IsolatedKey {
            fn new(tag: &str) -> Self {
                let nanos = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos();
                let name = format!(
                    "Software\\JDeckTests\\cmd-{pid}-{nanos}-{tag}",
                    pid = std::process::id(),
                    tag = tag
                );
                let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
                    .create_subkey(&name)
                    .expect("isolated HKCU test key");
                Self { key, name }
            }
            /// Re-open the already-existing key the same way the real GUI does.
            /// winreg's plain open_subkey() is read-only, so this exercises the
            /// write-access path that failed against a pre-existing Command Processor key.
            fn reopen(&self) -> RegKey {
                open_key_writable(HKEY_CURRENT_USER, &self.name, false).unwrap()
            }
            fn reopen_readonly(&self) -> RegKey {
                open_key_readonly(HKEY_CURRENT_USER, &self.name).unwrap()
            }
        }
        impl Drop for IsolatedKey {
            fn drop(&mut self) {
                let _ = self.key.delete_value("AutoRun");
                let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey(&self.name);
            }
        }

        struct Fixture {
            _temp: tempfile::TempDir,
            store: ConfigStore,
            shim: PathBuf,
        }
        impl Fixture {
            fn new(tag: &str, home_name: &str) -> Self {
                let temp = tempfile::tempdir().unwrap();
                let store = ConfigStore::new(temp.path().join(home_name));
                store.initialize().unwrap();
                let shim = temp.path().join("launcher.exe");
                fs::write(&shim, b"native launcher fixture").unwrap();
                let _ = tag;
                Self {
                    _temp: temp,
                    store,
                    shim,
                }
            }
        }

        fn value_text(key: &RegKey) -> Option<String> {
            text_of(&read_value(key, "AutoRun").unwrap()).unwrap()
        }

        #[test]
        fn machine_path_conflicts_are_listed_for_the_real_system() {
            let conflicts = machine_conflicts();
            assert!(conflicts.iter().all(|entry| looks_like_java_bin(entry)));
        }

        #[test]
        fn fresh_install_appends_hook_and_writes_backup() {
            let iso = IsolatedKey::new("fresh");
            let fixture = Fixture::new("fresh", "home-a");
            let outcome = install_in_key(&fixture.store, &fixture.shim, false, &iso.key).unwrap();
            assert!(outcome.changed);
            assert!(outcome.backup_path.unwrap().is_file());
            let text = value_text(&iso.key).unwrap();
            assert!(text.contains(HOOK_NAME));
            assert_eq!(read_value(&iso.key, "AutoRun").unwrap().unwrap().kind, 2);
            assert!(fixture.store.home().join("shims/java.exe").is_file());
            let status = detect_in_key(&fixture.store, &iso.key).unwrap();
            assert!(status.cmd_autorun_installed);
            assert!(status.cmd_autorun_other_profile.is_none());
        }

        #[test]
        fn existing_autorun_is_appended_and_its_kind_preserved() {
            let iso = IsolatedKey::new("append");
            let fixture = Fixture::new("append", "home-a");
            write_value(
                &iso.key,
                "AutoRun",
                &Some(RegistryValue::string("echo user-command", 1)),
            )
            .unwrap();
            install_in_key(&fixture.store, &fixture.shim, false, &iso.key).unwrap();
            let text = value_text(&iso.key).unwrap();
            assert!(text.starts_with("echo user-command & if exist "));
            assert_eq!(read_value(&iso.key, "AutoRun").unwrap().unwrap().kind, 1);
        }

        #[test]
        fn repeated_install_is_idempotent() {
            let iso = IsolatedKey::new("idempotent");
            let fixture = Fixture::new("idempotent", "home-a");
            assert!(
                install_in_key(&fixture.store, &fixture.shim, false, &iso.key)
                    .unwrap()
                    .changed
            );
            let once = value_text(&iso.key).unwrap();
            assert!(
                !install_in_key(&fixture.store, &fixture.shim, false, &iso.key)
                    .unwrap()
                    .changed
            );
            assert_eq!(value_text(&iso.key).unwrap(), once);
            assert_eq!(once.matches(HOOK_NAME).count(), 2);
        }

        #[test]
        fn other_profile_is_detected_and_can_be_retargeted() {
            let iso = IsolatedKey::new("other");
            let first = Fixture::new("other-a", "home-a");
            install_in_key(&first.store, &first.shim, false, &iso.key).unwrap();
            let second = Fixture::new("other-b", "home-b");
            let status = detect_in_key(&second.store, &iso.key).unwrap();
            assert!(!status.cmd_autorun_installed);
            assert!(status.cmd_autorun_other_profile.is_some());
            assert!(install_in_key(&second.store, &second.shim, false, &iso.key).is_err());
            assert!(
                install_in_key(&second.store, &second.shim, true, &iso.key)
                    .unwrap()
                    .changed
            );
            let text = value_text(&iso.key).unwrap();
            assert!(!text.contains("home-a"));
            assert!(text.contains("home-b"));
        }

        #[test]
        fn remove_restores_exact_previous_value_and_refuses_external_edits() {
            let iso = IsolatedKey::new("remove");
            let fixture = Fixture::new("remove", "home-a");
            write_value(
                &iso.key,
                "AutoRun",
                &Some(RegistryValue::string("echo keep-me", 1)),
            )
            .unwrap();
            let original = read_value(&iso.key, "AutoRun").unwrap();
            install_in_key(&fixture.store, &fixture.shim, false, &iso.key).unwrap();

            write_value(
                &iso.key,
                "AutoRun",
                &Some(RegistryValue::string("echo external", 1)),
            )
            .unwrap();
            assert!(remove_in_key(&fixture.store, &iso.key).is_err());
            assert_eq!(value_text(&iso.key).unwrap(), "echo external");

            let receipt: CmdReceipt =
                serde_json::from_slice(&fs::read(fixture.store.home().join(RECEIPT_NAME)).unwrap())
                    .unwrap();
            write_value(&iso.key, "AutoRun", &receipt.after).unwrap();
            remove_in_key(&fixture.store, &iso.key).unwrap();
            assert_eq!(read_value(&iso.key, "AutoRun").unwrap(), original);
            remove_in_key(&fixture.store, &iso.key).unwrap(); // idempotent
        }

        #[test]
        fn install_and_remove_work_on_a_preexisting_key_reopened_for_update() {
            // Mirrors the real failure: HKCU\...\Command Processor already exists
            // (e.g. an Anaconda AutoRun) and must be re-opened for writing.
            let iso = IsolatedKey::new("reopen");
            let fixture = Fixture::new("reopen", "home-a");
            write_value(
                &iso.key,
                "AutoRun",
                &Some(RegistryValue::string(
                    r#"if exist "C:\other\hook.bat" "C:\other\hook.bat""#,
                    2,
                )),
            )
            .unwrap();
            let original = read_value(&iso.key, "AutoRun").unwrap();

            // Re-open through the exact helper used by install()/remove() in the app.
            let for_install = iso.reopen();
            install_in_key(&fixture.store, &fixture.shim, false, &for_install).unwrap();
            let installed = read_value(&iso.key, "AutoRun").unwrap().unwrap();
            assert!(installed.text().unwrap().contains(HOOK_NAME));
            assert_eq!(installed.kind, 2);

            let for_remove = iso.reopen();
            remove_in_key(&fixture.store, &for_remove).unwrap();
            assert_eq!(read_value(&iso.key, "AutoRun").unwrap(), original);
        }

        #[test]
        fn illegal_home_is_rejected_before_any_write() {
            let iso = IsolatedKey::new("illegal");
            let temp = tempfile::tempdir().unwrap();
            let store = ConfigStore::new(temp.path().join("bad%home"));
            store.initialize().unwrap();
            let shim = temp.path().join("launcher.exe");
            fs::write(&shim, b"fixture").unwrap();
            assert!(install_in_key(&store, &shim, false, &iso.key).is_err());
            assert!(value_text(&iso.key).is_none());
        }

        #[test]
        fn detect_works_with_readonly_handle_and_failed_write_leaves_no_receipt() {
            let iso = IsolatedKey::new("readonly");
            let fixture = Fixture::new("readonly", "home-a");
            let readonly = iso.reopen_readonly();
            let status = detect_in_key(&fixture.store, &readonly).unwrap();
            assert!(!status.cmd_autorun_installed);
            assert!(install_in_key(&fixture.store, &fixture.shim, false, &readonly).is_err());
            assert!(!fixture.store.home().join(RECEIPT_NAME).exists());
        }
    }
}

#[cfg(windows)]
pub use win::{detect, detect_global_for_doctor, install, remove};

#[cfg(not(windows))]
pub fn detect(_store: &crate::config::ConfigStore) -> crate::Result<CmdStatus> {
    Ok(CmdStatus::default())
}

#[cfg(not(windows))]
pub fn install(
    _store: &crate::config::ConfigStore,
    _shim_source: &Path,
    _replace_other: bool,
) -> crate::Result<InstallOutcome> {
    Err(crate::Error::Invalid(
        "CMD AutoRun integration is supported on Windows only".into(),
    ))
}

#[cfg(not(windows))]
pub fn remove(_store: &crate::config::ConfigStore) -> crate::Result<()> {
    Err(crate::Error::Invalid(
        "CMD AutoRun integration is supported on Windows only".into(),
    ))
}

#[cfg(not(windows))]
pub fn detect_global_for_doctor() -> CmdStatus {
    CmdStatus::default()
}
