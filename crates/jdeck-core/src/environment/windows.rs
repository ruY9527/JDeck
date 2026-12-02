use super::{EnvironmentState, RegistryValue};
use crate::{Error, Result};
use std::{
    fs,
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
    path::Path,
};
use windows_sys::Win32::{
    Storage::FileSystem::{FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT},
    System::{Ioctl::FSCTL_SET_REPARSE_POINT, IO::DeviceIoControl},
    UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, SMTO_BLOCK, WM_SETTINGCHANGE,
    },
};
use winreg::{
    enums::{HKEY_CURRENT_USER, REG_EXPAND_SZ, REG_SZ},
    RegKey, RegValue,
};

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
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn read(_profile_home: &Path) -> Result<EnvironmentState> {
    match RegKey::predef(HKEY_CURRENT_USER).open_subkey("Environment") {
        Ok(key) => read_key(&key),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(EnvironmentState::Windows {
            path: None,
            java_home: None,
        }),
        Err(e) => Err(e.into()),
    }
}

fn read_key(key: &RegKey) -> Result<EnvironmentState> {
    Ok(EnvironmentState::Windows {
        path: read_value(key, "Path")?,
        java_home: read_value(key, "JAVA_HOME")?,
    })
}

pub fn desired(before: &EnvironmentState, home: &Path, sync: bool) -> Result<EnvironmentState> {
    let EnvironmentState::Windows { path, java_home } = before else {
        return Err(Error::Invalid(
            "Expected a Windows environment snapshot".into(),
        ));
    };
    let text = path
        .as_ref()
        .map(RegistryValue::text)
        .transpose()?
        .unwrap_or_default();
    let shims = home.join("shims");
    let shims = shims
        .to_str()
        .ok_or_else(|| Error::Invalid("Shim path is not Unicode".into()))?;
    let updated = super::prepend_windows_path(&text, shims)?;
    Ok(EnvironmentState::Windows {
        path: Some(RegistryValue::string(
            &updated,
            path.as_ref().map(|v| v.kind).unwrap_or(2),
        )),
        java_home: if sync {
            Some(RegistryValue::string(
                home.join("current")
                    .to_str()
                    .ok_or_else(|| Error::Invalid("Current path is not Unicode".into()))?,
                1,
            ))
        } else {
            java_home.clone()
        },
    })
}

pub fn write(state: &EnvironmentState) -> Result<()> {
    if !matches!(state, EnvironmentState::Windows { .. }) {
        return Err(Error::Invalid(
            "Cannot write another platform's environment on Windows".into(),
        ));
    }
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey("Environment")?;
    write_key(&key, state)
}

fn write_key(key: &RegKey, state: &EnvironmentState) -> Result<()> {
    let EnvironmentState::Windows { path, java_home } = state else {
        return Err(Error::Invalid(
            "Cannot write another platform's environment on Windows".into(),
        ));
    };
    for (name, value) in [("Path", path), ("JAVA_HOME", java_home)] {
        match value {
            Some(value) => {
                value.text()?;
                let vtype = match value.kind {
                    1 => REG_SZ,
                    2 => REG_EXPAND_SZ,
                    _ => return Err(Error::Invalid("Unsupported registry type".into())),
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
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
            },
        }
    }
    Ok(())
}

pub fn broadcast() -> std::io::Result<()> {
    let text: Vec<u16> = "Environment\0".encode_utf16().collect();
    let mut result = 0usize;
    // The buffer lives until the synchronous message completes; hung recipients time out.
    let sent = unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            text.as_ptr() as isize,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            1000,
            &mut result,
        )
    };
    if sent == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn create_directory_link(target: &Path, link: &Path) -> Result<()> {
    let target = crate::platform::canonical_jdk_home(target)?;
    let text = target
        .to_str()
        .ok_or_else(|| Error::Invalid("Junction target is not Unicode".into()))?;
    let substitute = if let Some(unc) = text.strip_prefix(r"\\") {
        format!(r"\??\UNC\{unc}")
    } else {
        format!(r"\??\{text}")
    };
    let substitute: Vec<u16> = substitute.encode_utf16().collect();
    let print: Vec<u16> = text.encode_utf16().collect();
    let data_len = 8 + (substitute.len() + 1 + print.len() + 1) * 2;
    if data_len + 8 > 16 * 1024 {
        return Err(Error::Invalid("Junction target is too long".into()));
    }
    let mut buffer = Vec::with_capacity(data_len + 8);
    buffer.extend_from_slice(&0xa0000003u32.to_le_bytes()); // IO_REPARSE_TAG_MOUNT_POINT
    for value in [
        data_len as u16,
        0,
        0,
        (substitute.len() * 2) as u16,
        ((substitute.len() + 1) * 2) as u16,
        (print.len() * 2) as u16,
    ] {
        buffer.extend_from_slice(&value.to_le_bytes());
    }
    for value in substitute
        .into_iter()
        .chain(Some(0))
        .chain(print)
        .chain(Some(0))
    {
        buffer.extend_from_slice(&value.to_le_bytes());
    }
    fs::create_dir(link)?;
    let result = (|| -> Result<()> {
        let file = fs::OpenOptions::new()
            .access_mode(0x40000000)
            .share_mode(7)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(link)
            .map_err(|source| Error::DirectoryLink {
                operation: "打开目录联接",
                path: link.into(),
                source,
            })?;
        let mut returned = 0;
        // The byte buffer follows Microsoft's mount-point REPARSE_DATA_BUFFER layout.
        let success = unsafe {
            DeviceIoControl(
                file.as_raw_handle(),
                FSCTL_SET_REPARSE_POINT,
                buffer.as_ptr().cast(),
                buffer.len() as u32,
                std::ptr::null_mut(),
                0,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if success == 0 {
            return Err(Error::DirectoryLink {
                operation: "FSCTL_SET_REPARSE_POINT",
                path: link.into(),
                source: std::io::Error::last_os_error(),
            });
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir(link);
    }
    result
}

pub fn remove_directory_link(path: &Path) -> Result<()> {
    fs::read_link(path)?; // Reject real directories before deleting the link itself.
    fs::remove_dir(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_roundtrip_in_isolated_user_test_key() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let name = format!("Software\\JDeckTests\\{}-{stamp}", std::process::id());
        struct Cleanup {
            key: RegKey,
            name: String,
        }
        impl Drop for Cleanup {
            fn drop(&mut self) {
                for value in ["Path", "JAVA_HOME", "Unrelated"] {
                    let _ = self.key.delete_value(value);
                }
                let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey(&self.name);
            }
        }
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(&name)
            .expect("Cannot create isolated HKCU test key");
        let guard = Cleanup { key, name };
        guard.key.set_value("Unrelated", &"keep").unwrap();
        let before = EnvironmentState::Windows {
            path: Some(RegistryValue::string(r"%USERPROFILE%\legacy;C:\tools", 2)),
            java_home: None,
        };
        write_key(&guard.key, &before).unwrap();
        assert_eq!(read_key(&guard.key).unwrap(), before);
        let after = desired(&before, Path::new(r"C:\JDeckTest"), true).unwrap();
        write_key(&guard.key, &after).unwrap();
        assert_eq!(read_key(&guard.key).unwrap(), after);
        super::super::restore_if_unchanged(
            &before,
            &after,
            &read_key(&guard.key).unwrap(),
            |state| write_key(&guard.key, state),
        )
        .unwrap();
        assert_eq!(read_key(&guard.key).unwrap(), before);
        assert_eq!(
            guard.key.get_value::<String, _>("Unrelated").unwrap(),
            "keep"
        );
    }

    #[test]
    fn registry_plan_preserves_type_variables_and_optional_java_home() {
        let before = EnvironmentState::Windows {
            path: Some(RegistryValue::string(r"%JAVA_HOME%\bin;C:\tools", 2)),
            java_home: Some(RegistryValue::string(r"C:\old-jdk", 1)),
        };
        let home = Path::new(r"C:\Users\demo\.jdeck");
        let after = desired(&before, home, false).unwrap();
        let EnvironmentState::Windows {
            ref path,
            ref java_home,
        } = after
        else {
            unreachable!()
        };
        assert_eq!(path.as_ref().unwrap().kind, 2);
        assert_eq!(
            path.as_ref().unwrap().text().unwrap(),
            r"C:\Users\demo\.jdeck\shims;%JAVA_HOME%\bin;C:\tools"
        );
        assert_eq!(java_home.as_ref().unwrap().text().unwrap(), r"C:\old-jdk");
        assert_eq!(desired(&after, home, false).unwrap(), after);
        let EnvironmentState::Windows { java_home, .. } = desired(&before, home, true).unwrap()
        else {
            unreachable!()
        };
        assert_eq!(
            java_home.unwrap().text().unwrap(),
            r"C:\Users\demo\.jdeck\current"
        );
    }
}
