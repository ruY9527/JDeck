//! Portable shell file operations, used by the macOS backend and exercised on all hosts.
use super::{EnvironmentState, ShellFile};
use crate::{Error, Result};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, io::Write, path::Path};

pub fn read(profile_home: &Path) -> Result<EnvironmentState> {
    let mut files = Vec::new();
    for name in [".zshrc", ".bash_profile"] {
        let path = profile_home.join(name);
        let (contents, unix_mode) = match fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
                #[cfg(unix)]
                let mode = Some(meta.permissions().mode() & 0o7777);
                #[cfg(not(unix))]
                let mode = None;
                (Some(fs::read(&path)?), mode)
            }
            Ok(_) => {
                return Err(Error::Invalid(format!(
                    "{} is not a regular shell file; integrate JDeck manually without replacing it",
                    path.display()
                )))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (None, None),
            Err(e) => return Err(e.into()),
        };
        files.push(ShellFile {
            path,
            contents,
            unix_mode,
        });
    }
    Ok(EnvironmentState::Macos { files })
}

pub fn desired(before: &EnvironmentState, home: &Path, sync: bool) -> Result<EnvironmentState> {
    let EnvironmentState::Macos { files } = before else {
        return Err(Error::Invalid(
            "Expected a shell environment snapshot".into(),
        ));
    };
    let mut files = files.clone();
    for file in &mut files {
        let text = std::str::from_utf8(file.contents.as_deref().unwrap_or_default())
            .map_err(|_| Error::Invalid(format!("{} is not UTF-8", file.path.display())))?;
        file.contents = Some(super::edit_shell_block(text, Some(home), sync)?.into_bytes());
        #[cfg(unix)]
        {
            file.unix_mode = Some(file.unix_mode.unwrap_or(0o600));
        }
    }
    Ok(EnvironmentState::Macos { files })
}

pub fn write(state: &EnvironmentState) -> Result<()> {
    let EnvironmentState::Macos { files } = state else {
        return Err(Error::Invalid("Expected shell file state".into()));
    };
    for file in files {
        if let Ok(meta) = fs::symlink_metadata(&file.path) {
            if !meta.is_file() || meta.file_type().is_symlink() {
                return Err(Error::Invalid(format!(
                    "Shell file changed type: {}",
                    file.path.display()
                )));
            }
        }
        match &file.contents {
            Some(contents) => {
                let parent = file
                    .path
                    .parent()
                    .ok_or_else(|| Error::Invalid("Shell file has no parent".into()))?;
                let mut temp = tempfile::NamedTempFile::new_in(parent)?;
                temp.write_all(contents)?;
                #[cfg(unix)]
                temp.as_file()
                    .set_permissions(fs::Permissions::from_mode(file.unix_mode.unwrap_or(0o600)))?;
                temp.as_file().sync_all()?;
                temp.persist(&file.path).map_err(|e| Error::Io(e.error))?;
            }
            None => match fs::remove_file(&file.path) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            },
        }
    }
    Ok(())
}
