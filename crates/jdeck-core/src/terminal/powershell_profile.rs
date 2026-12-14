//! User-scope PowerShell 5.1 / 7+ profile integration.
//!
//! The profile is user data: every mutation is backed up, written atomically,
//! and removal compares bytes before restoring or stripping only our block.

use crate::{config::ConfigStore, model::platform_path_key, shims, Error, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    ops::Range,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const BEGIN: &str = "# >>> JDeck initialize >>>";
const END: &str = "# <<< JDeck initialize <<<";
const RECEIPT: &str = "ps-integration-receipt.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct PowerShellProfileStatus {
    pub edition: String,
    pub path: PathBuf,
    pub exists: bool,
    pub installed: bool,
    pub other_profile: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct PowerShellStatus {
    pub installed: bool,
    pub profiles: Vec<PowerShellProfileStatus>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallOutcome {
    pub changed: bool,
    pub backup_paths: Vec<PathBuf>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct ProfileReceipt {
    path: PathBuf,
    before: Option<Vec<u8>>,
    after: Vec<u8>,
    restore: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct PowerShellReceipt {
    schema_version: u32,
    home: PathBuf,
    profiles: Vec<ProfileReceipt>,
}

#[derive(Serialize)]
struct ProfileBackup<'a> {
    schema_version: u32,
    path: &'a Path,
    contents: Option<&'a [u8]>,
}

fn same_path(a: &Path, b: &Path) -> bool {
    platform_path_key(a) == platform_path_key(b)
}

fn stamp() -> Result<String> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| Error::Invalid(error.to_string()))?
        .as_nanos()
        .to_string())
}

fn newline_for(text: &str) -> &'static str {
    if text.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn managed_block(home: &Path, newline: &str) -> Result<String> {
    let shims = home.join("shims");
    let text = shims
        .to_str()
        .ok_or_else(|| Error::Invalid("JDeck shims path is not Unicode".into()))?;
    if text.contains(['\r', '\n', '\0']) {
        return Err(Error::Invalid("JDeck shims path contains a newline".into()));
    }
    let quoted = text.replace('\'', "''");
    Ok([
        BEGIN.to_owned(),
        format!("$__jdeck_shims = '{quoted}'"),
        "if (Test-Path -LiteralPath (Join-Path $__jdeck_shims 'java.exe')) {".into(),
        "    if (-not $env:PATH.StartsWith($__jdeck_shims + ';', [StringComparison]::OrdinalIgnoreCase) -and -not $env:PATH.Equals($__jdeck_shims, [StringComparison]::OrdinalIgnoreCase)) {".into(),
        "        $env:PATH = $__jdeck_shims + ';' + $env:PATH".into(),
        "    }".into(),
        "}".into(),
        "Remove-Variable __jdeck_shims -ErrorAction SilentlyContinue".into(),
        END.to_owned(),
        String::new(),
    ]
    .join(newline))
}

fn block_range(text: &str) -> Result<Option<Range<usize>>> {
    let begin = text.find(BEGIN);
    let end = text.find(END);
    match (begin, end) {
        (None, None) => Ok(None),
        (Some(start), Some(end_start)) if start <= end_start => {
            let mut end = end_start + END.len();
            if text[end..].starts_with("\r\n") {
                end += 2;
            } else if text[end..].starts_with('\n') {
                end += 1;
            }
            if text[end..].contains(BEGIN) {
                return Err(Error::Invalid(
                    "Multiple JDeck PowerShell blocks found; preserve the file and repair it manually".into(),
                ));
            }
            Ok(Some(start..end))
        }
        _ => Err(Error::Invalid(
            "JDeck PowerShell block markers are incomplete or reversed".into(),
        )),
    }
}

fn block_shims(text: &str) -> Result<Option<PathBuf>> {
    let Some(range) = block_range(text)? else {
        return Ok(None);
    };
    let block = &text[range];
    for line in block.lines() {
        let line = line.trim();
        if let Some(value) = line
            .strip_prefix("$__jdeck_shims = '")
            .and_then(|line| line.strip_suffix('\''))
        {
            return Ok(Some(PathBuf::from(value.replace("''", "'"))));
        }
    }
    Err(Error::Invalid(
        "JDeck PowerShell block is damaged; refusing automatic replacement".into(),
    ))
}

fn decode_profile(bytes: &[u8]) -> Result<(String, bool)> {
    let (bom, body) = if let Some(body) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        (true, body)
    } else {
        (false, bytes)
    };
    let text = String::from_utf8(body.to_vec())
        .map_err(|_| Error::Invalid("PowerShell Profile must be UTF-8; no changes made".into()))?;
    Ok((text, bom))
}

fn encode_profile(text: &str, bom: bool) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() + if bom { 3 } else { 0 });
    if bom {
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

fn strip_block(text: &str) -> Result<String> {
    let Some(range) = block_range(text)? else {
        return Ok(text.to_owned());
    };
    let mut result = String::with_capacity(text.len() - range.len());
    result.push_str(&text[..range.start]);
    result.push_str(&text[range.end..]);
    Ok(result)
}

fn updated_text(current: &str, home: &Path, replace_other: bool) -> Result<(String, String)> {
    let newline = newline_for(current);
    let restore = match block_shims(current)? {
        Some(shims) if same_path(&shims, &home.join("shims")) => {
            return Ok((current.to_owned(), strip_block(current)?))
        }
        Some(shims) if !replace_other => {
            return Err(Error::Invalid(format!(
                "PowerShell Profile points to another JDeck directory: {}",
                shims.display()
            )))
        }
        Some(_) | None => strip_block(current)?,
    };
    let mut after = restore.clone();
    if !after.is_empty() && !after.ends_with(['\r', '\n']) {
        after.push_str(newline);
    }
    after.push_str(&managed_block(home, newline)?);
    Ok((after, restore))
}

fn lock(home: &Path) -> Result<fs::File> {
    use fs2::FileExt;
    fs::create_dir_all(home)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(home.join("ps-integration.lock"))?;
    file.lock_exclusive()?;
    Ok(file)
}

fn read_receipt(home: &Path) -> Result<Option<PowerShellReceipt>> {
    let path = home.join(RECEIPT);
    if !path.is_file() {
        return Ok(None);
    }
    let receipt: PowerShellReceipt = serde_json::from_slice(&fs::read(path)?)?;
    if receipt.schema_version != 1 || !same_path(&receipt.home, home) {
        return Err(Error::Invalid(
            "Unrecognized PowerShell integration receipt".into(),
        ));
    }
    Ok(Some(receipt))
}

fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| Error::Invalid("Profile path has no parent".into()))?;
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(contents)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist(path)
        .map_err(|error| Error::Io(error.error))?;
    Ok(())
}

fn save_backup(home: &Path, path: &Path, contents: Option<&[u8]>) -> Result<PathBuf> {
    let directory = home.join("backups");
    fs::create_dir_all(&directory)?;
    let destination = directory.join(format!(
        "ps-profile-{}-{}.json",
        std::process::id(),
        stamp()?
    ));
    let backup = ProfileBackup {
        schema_version: 1,
        path,
        contents,
    };
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&destination)?;
    file.write_all(&serde_json::to_vec_pretty(&backup)?)?;
    file.sync_all()?;
    Ok(destination)
}

#[cfg(windows)]
fn default_profiles() -> Result<Vec<(String, PathBuf)>> {
    let documents = dirs::document_dir()
        .ok_or_else(|| Error::Invalid("Windows Documents directory is unavailable".into()))?;
    Ok(vec![
        (
            "Windows PowerShell 5.1".into(),
            documents.join("WindowsPowerShell/Microsoft.PowerShell_profile.ps1"),
        ),
        (
            "PowerShell 7+".into(),
            documents.join("PowerShell/Microsoft.PowerShell_profile.ps1"),
        ),
    ])
}

#[cfg(not(windows))]
fn default_profiles() -> Result<Vec<(String, PathBuf)>> {
    Ok(Vec::new())
}

fn detect_paths(home: &Path, profiles: &[(String, PathBuf)]) -> Result<PowerShellStatus> {
    let mut result = Vec::new();
    for (edition, path) in profiles {
        let bytes = match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        let shims = bytes
            .as_deref()
            .map(decode_profile)
            .transpose()?
            .map(|(text, _)| block_shims(&text))
            .transpose()?
            .flatten();
        let installed = shims
            .as_ref()
            .is_some_and(|value| same_path(value, &home.join("shims")));
        let other_profile = shims.and_then(|value| {
            (!installed).then(|| {
                value
                    .parent()
                    .unwrap_or(&value)
                    .to_string_lossy()
                    .into_owned()
            })
        });
        result.push(PowerShellProfileStatus {
            edition: edition.clone(),
            path: path.clone(),
            exists: bytes.is_some(),
            installed,
            other_profile,
        });
    }
    let installed = !result.is_empty() && result.iter().all(|profile| profile.installed);
    Ok(PowerShellStatus {
        installed,
        profiles: result,
        error: None,
    })
}

pub fn detect(store: &ConfigStore) -> Result<PowerShellStatus> {
    detect_paths(store.home(), &default_profiles()?)
}

fn restore_written_profiles(
    written: &[&ProfileReceipt],
    write: &mut dyn FnMut(&Path, &[u8]) -> Result<()>,
) -> Vec<String> {
    let mut errors = Vec::new();
    for receipt in written.iter().rev() {
        let result = match &receipt.before {
            Some(before) => write(&receipt.path, before).and_then(|()| {
                let current = fs::read(&receipt.path)?;
                if current == *before {
                    Ok(())
                } else {
                    Err(Error::Invalid(
                        "PowerShell Profile rollback verification failed".into(),
                    ))
                }
            }),
            None => match fs::remove_file(&receipt.path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.into()),
            },
        };
        if let Err(error) = result {
            errors.push(format!("{}: {error}", receipt.path.display()));
        }
    }
    errors
}

fn install_paths_with_writer(
    store: &ConfigStore,
    shim_source: &Path,
    profiles: &[(String, PathBuf)],
    replace_other: bool,
    write: &mut dyn FnMut(&Path, &[u8]) -> Result<()>,
) -> Result<InstallOutcome> {
    let deployment = shims::deploy(store, shim_source)?;
    let _lock = lock(store.home())?;
    let existing_receipt = read_receipt(store.home())?;
    let mut receipts = Vec::new();
    let mut pending = Vec::new();
    for (_, path) in profiles {
        let before = match fs::read(path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if let Some(receipt) = existing_receipt.as_ref().and_then(|receipt| {
            receipt
                .profiles
                .iter()
                .find(|receipt| same_path(&receipt.path, path))
        }) {
            if before.as_deref() == Some(receipt.after.as_slice()) {
                receipts.push(receipt.clone());
                continue;
            }
            if before != receipt.before {
                let current_home = before
                    .as_deref()
                    .map(decode_profile)
                    .transpose()?
                    .map(|(text, _)| block_shims(&text))
                    .transpose()?
                    .flatten();
                if current_home
                    .as_ref()
                    .is_some_and(|value| same_path(value, &store.home().join("shims")))
                {
                    // Later edits outside our intact block are valuable user data.
                    receipts.push(receipt.clone());
                    continue;
                }
                return Err(Error::Invalid(format!(
                    "PowerShell Profile changed since JDeck setup: {}",
                    path.display()
                )));
            }
        }
        let (text, bom) = before
            .as_deref()
            .map_or(Ok((String::new(), false)), decode_profile)?;
        let (after, restore) = updated_text(&text, store.home(), replace_other)?;
        if before.as_deref() == Some(after.as_bytes())
            || (after == text && existing_receipt.is_none())
        {
            return Err(Error::Invalid(format!(
                "PowerShell block already exists but its receipt is missing: {}",
                path.display()
            )));
        }
        let after = encode_profile(&after, bom);
        let restore = before.is_some().then(|| encode_profile(&restore, bom));
        let update = ProfileReceipt {
            path: path.clone(),
            before,
            after,
            restore,
        };
        receipts.push(update.clone());
        pending.push(update);
    }

    // Parse and validate every Profile before the first Profile mutation. The
    // receipt is serialized up front too, but committed only after all writes.
    let changed = !pending.is_empty();
    let receipt = PowerShellReceipt {
        schema_version: 1,
        home: store.home().into(),
        profiles: receipts,
    };
    let receipt_bytes = serde_json::to_vec_pretty(&receipt)?;
    let receipt_changed = changed || existing_receipt.as_ref() != Some(&receipt);
    let mut backups = Vec::new();
    let mut written = Vec::new();
    let commit = (|| -> Result<()> {
        for update in &pending {
            backups.push(save_backup(
                store.home(),
                &update.path,
                update.before.as_deref(),
            )?);
            // Include the attempted write: an I/O error can leave its final state
            // uncertain, and restoring the known before bytes is idempotent.
            written.push(update);
            write(&update.path, &update.after)?;
            if fs::read(&update.path)? != update.after {
                return Err(Error::Invalid(
                    "PowerShell Profile write verification failed".into(),
                ));
            }
        }
        if receipt_changed {
            write(&store.home().join(RECEIPT), &receipt_bytes)?;
        }
        Ok(())
    })();
    if let Err(error) = commit {
        let rollback_errors = restore_written_profiles(&written, write);
        if rollback_errors.is_empty() {
            return Err(error);
        }
        return Err(Error::Invalid(format!(
            "PowerShell Profile installation failed: {error}; rollback also failed: {}",
            rollback_errors.join("; ")
        )));
    }
    Ok(InstallOutcome {
        changed,
        backup_paths: backups,
        warnings: deployment.warnings,
    })
}

fn install_paths(
    store: &ConfigStore,
    shim_source: &Path,
    profiles: &[(String, PathBuf)],
    replace_other: bool,
) -> Result<InstallOutcome> {
    install_paths_with_writer(
        store,
        shim_source,
        profiles,
        replace_other,
        &mut write_atomic,
    )
}

pub fn install(
    store: &ConfigStore,
    shim_source: &Path,
    replace_other: bool,
) -> Result<InstallOutcome> {
    install_paths(store, shim_source, &default_profiles()?, replace_other)
}

fn remove_paths(store: &ConfigStore, profiles: &[PathBuf]) -> Result<()> {
    let _lock = lock(store.home())?;
    let Some(receipt) = read_receipt(store.home())? else {
        return Ok(());
    };
    for expected in &receipt.profiles {
        if !profiles.iter().any(|path| same_path(path, &expected.path)) {
            continue;
        }
        let current = match fs::read(&expected.path) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(error.into()),
        };
        if current == expected.before {
            continue;
        }
        if current.is_none() {
            return Err(Error::Invalid(format!(
                "PowerShell Profile was removed externally: {}",
                expected.path.display()
            )));
        }
        let current = current.unwrap();
        let target = if current == expected.after {
            expected.restore.clone()
        } else {
            let (text, bom) = decode_profile(&current)?;
            let shims = block_shims(&text)?;
            if !shims
                .as_ref()
                .is_some_and(|value| same_path(value, &store.home().join("shims")))
            {
                return Err(Error::Invalid(format!(
                    "PowerShell Profile changed since setup; refusing to overwrite: {}",
                    expected.path.display()
                )));
            }
            let stripped = strip_block(&text)?;
            (stripped != text).then(|| encode_profile(&stripped, bom))
        };
        save_backup(store.home(), &expected.path, Some(&current))?;
        match target {
            Some(target) => write_atomic(&expected.path, &target)?,
            None => match fs::remove_file(&expected.path) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => return Err(error.into()),
            },
        }
    }
    fs::remove_file(store.home().join(RECEIPT))?;
    Ok(())
}

pub fn remove(store: &ConfigStore) -> Result<()> {
    let paths = default_profiles()?
        .into_iter()
        .map(|(_, path)| path)
        .collect::<Vec<_>>();
    remove_paths(store, &paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (tempfile::TempDir, ConfigStore, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("home"));
        store.initialize().unwrap();
        let shim = temp.path().join("shim.exe");
        fs::write(&shim, b"fixture").unwrap();
        (temp, store, shim)
    }

    #[test]
    fn block_is_idempotent_and_preserves_user_lines_and_bom() {
        let home = Path::new("C:\\Users\\demo\\.jdeck");
        let original = "# user before\r\n$env:EDITOR = 'code'\r\n";
        let (after, restore) = updated_text(original, home, false).unwrap();
        assert!(after.starts_with(original));
        assert_eq!(restore, original);
        assert_eq!(updated_text(&after, home, false).unwrap().0, after);
        assert_eq!(strip_block(&after).unwrap(), original);
        let bytes = encode_profile(&after, true);
        assert_eq!(decode_profile(&bytes).unwrap(), (after, true));
        assert!(block_range("# >>> JDeck initialize >>>\n# broken").is_err());
    }

    #[test]
    fn detects_and_retargets_an_old_profile_without_losing_other_content() {
        let old = Path::new("C:\\old\\.jdeck");
        let new = Path::new("C:\\new\\.jdeck");
        let old_text = managed_block(old, "\n").unwrap();
        assert!(updated_text(&old_text, new, false).is_err());
        let (after, restore) = updated_text(&format!("$user = 1\n{old_text}"), new, true).unwrap();
        assert!(after.contains("$user = 1"));
        let expected_shims = new.join("shims");
        assert!(after.contains(expected_shims.to_str().unwrap()));
        assert!(!after.contains("C:\\old\\.jdeck"));
        assert_eq!(restore, "$user = 1\n");
    }

    #[test]
    fn install_remove_preserves_later_edits_and_is_idempotent() {
        let (temp, store, shim) = fixture();
        let profile = temp
            .path()
            .join("documents/PowerShell/Microsoft.PowerShell_profile.ps1");
        let targets = vec![("PowerShell 7+".into(), profile.clone())];
        let first = install_paths(&store, &shim, &targets, false).unwrap();
        assert!(first.changed);
        let installed = fs::read(&profile).unwrap();
        let second = install_paths(&store, &shim, &targets, false).unwrap();
        assert!(!second.changed);
        assert_eq!(fs::read(&profile).unwrap(), installed);
        let mut edited = String::from_utf8(installed).unwrap();
        edited.push_str("# later user edit\n");
        write_atomic(&profile, edited.as_bytes()).unwrap();
        remove_paths(&store, std::slice::from_ref(&profile)).unwrap();
        assert_eq!(fs::read_to_string(&profile).unwrap(), "# later user edit\n");
        remove_paths(&store, std::slice::from_ref(&profile)).unwrap();
        assert!(!store.home().join(RECEIPT).exists());
        assert!(store.home().join("backups").read_dir().unwrap().count() >= 2);
    }

    #[test]
    fn damaged_or_changed_block_is_not_overwritten() {
        let (temp, store, shim) = fixture();
        let profile = temp.path().join("profile.ps1");
        let targets = vec![("test".into(), profile.clone())];
        install_paths(&store, &shim, &targets, false).unwrap();
        fs::write(&profile, "# >>> JDeck initialize >>>\n# damaged\n").unwrap();
        assert!(remove_paths(&store, std::slice::from_ref(&profile)).is_err());
        assert_eq!(
            fs::read_to_string(&profile).unwrap(),
            "# >>> JDeck initialize >>>\n# damaged\n"
        );
    }

    #[test]
    fn second_profile_write_failure_restores_written_profiles_in_reverse_order() {
        let (temp, store, shim) = fixture();
        let first = temp.path().join("first/profile.ps1");
        let second = temp.path().join("second/profile.ps1");
        fs::create_dir_all(first.parent().unwrap()).unwrap();
        fs::create_dir_all(second.parent().unwrap()).unwrap();
        let first_before = b"# first user bytes\r\n";
        let second_before = b"# second user bytes\n";
        fs::write(&first, first_before).unwrap();
        fs::write(&second, second_before).unwrap();
        let targets = vec![
            ("first".into(), first.clone()),
            ("second".into(), second.clone()),
        ];
        let receipt = store.home().join(RECEIPT);
        let mut calls = Vec::new();
        let mut fail_second = true;
        let error =
            install_paths_with_writer(&store, &shim, &targets, false, &mut |path, contents| {
                calls.push(path.to_path_buf());
                if same_path(path, &second) && fail_second {
                    fail_second = false;
                    return Err(Error::Io(std::io::Error::other(
                        "injected second Profile write failure",
                    )));
                }
                write_atomic(path, contents)
            })
            .unwrap_err();

        assert!(error
            .to_string()
            .contains("injected second Profile write failure"));
        assert_eq!(fs::read(&first).unwrap(), first_before);
        assert_eq!(fs::read(&second).unwrap(), second_before);
        assert!(!receipt.exists());
        assert_eq!(calls, vec![first.clone(), second.clone(), second, first]);
        assert_eq!(store.home().join("backups").read_dir().unwrap().count(), 2);
    }

    #[test]
    fn receipt_write_failure_restores_every_written_profile() {
        let (temp, store, shim) = fixture();
        let first = temp.path().join("first/profile.ps1");
        let second = temp.path().join("second/profile.ps1");
        fs::create_dir_all(first.parent().unwrap()).unwrap();
        fs::create_dir_all(second.parent().unwrap()).unwrap();
        let first_before = b"# first user bytes\r\n";
        let second_before = b"# second user bytes\n";
        fs::write(&first, first_before).unwrap();
        fs::write(&second, second_before).unwrap();
        let targets = vec![
            ("first".into(), first.clone()),
            ("second".into(), second.clone()),
        ];
        let receipt = store.home().join(RECEIPT);
        let error =
            install_paths_with_writer(&store, &shim, &targets, false, &mut |path, contents| {
                if same_path(path, &receipt) {
                    return Err(Error::Io(std::io::Error::other(
                        "injected receipt write failure",
                    )));
                }
                write_atomic(path, contents)
            })
            .unwrap_err();

        assert!(error.to_string().contains("injected receipt write failure"));
        assert_eq!(fs::read(&first).unwrap(), first_before);
        assert_eq!(fs::read(&second).unwrap(), second_before);
        assert!(!receipt.exists());
        assert_eq!(store.home().join("backups").read_dir().unwrap().count(), 2);
    }

    #[test]
    fn rollback_failures_are_aggregated_with_the_commit_error() {
        let (temp, store, shim) = fixture();
        let first = temp.path().join("first/profile.ps1");
        let second = temp.path().join("second/profile.ps1");
        fs::create_dir_all(first.parent().unwrap()).unwrap();
        fs::create_dir_all(second.parent().unwrap()).unwrap();
        let first_before = b"# first user bytes\r\n";
        fs::write(&first, first_before).unwrap();
        fs::write(&second, b"# second user bytes\n").unwrap();
        let targets = vec![
            ("first".into(), first.clone()),
            ("second".into(), second.clone()),
        ];
        let mut fail_second = true;
        let error =
            install_paths_with_writer(&store, &shim, &targets, false, &mut |path, contents| {
                if same_path(path, &second) && fail_second {
                    fail_second = false;
                    return Err(Error::Io(std::io::Error::other("injected commit failure")));
                }
                if same_path(path, &first) && contents == first_before {
                    return Err(Error::Io(std::io::Error::other(
                        "injected rollback failure",
                    )));
                }
                write_atomic(path, contents)
            })
            .unwrap_err();

        let message = error.to_string();
        assert!(message.contains("injected commit failure"));
        assert!(message.contains("rollback also failed"));
        assert!(message.contains("injected rollback failure"));
        assert!(message.contains(&first.display().to_string()));
    }

    #[cfg(windows)]
    #[test]
    fn real_powershell_prepends_shims_past_a_decoy_and_is_idempotent() {
        let (temp, store, shim) = fixture();
        let profile = temp.path().join("isolated-profile.ps1");
        let targets = vec![("test".into(), profile.clone())];
        install_paths(&store, &shim, &targets, false).unwrap();
        let deployed = store.home().join("shims").join("java.exe");
        let decoy = temp.path().join("decoy");
        fs::create_dir(&decoy).unwrap();
        fs::write(decoy.join("java.exe"), b"decoy").unwrap();
        let script = format!(
            "$env:PATH = '{}'; . '{}'; . '{}'; $first = $env:PATH; . '{}'; if ($env:PATH -ne $first) {{ throw 'PATH was prepended twice' }}; $command = Get-Command java; if ($command.Source -ne '{}') {{ throw \"Wrong java: $($command.Source)\" }}; [Console]::WriteLine($command.Source)",
            decoy.to_string_lossy().replace('\'', "''"),
            profile.to_string_lossy().replace('\'', "''"),
            profile.to_string_lossy().replace('\'', "''"),
            profile.to_string_lossy().replace('\'', "''"),
            deployed.to_string_lossy().replace('\'', "''"),
        );
        let output = crate::platform::java_command(Path::new("powershell.exe"))
            .args(["-NoProfile", "-Command", &script])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout).trim(),
            deployed.to_string_lossy()
        );
        remove_paths(&store, &[profile]).unwrap();
    }
}
