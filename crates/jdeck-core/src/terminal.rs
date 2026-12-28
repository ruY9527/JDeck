//! A Java selection and a shell's command search path are separate states.
use crate::{config::ConfigStore, model::platform_path_key, Error, Result};
use serde::Serialize;
use std::{ffi::OsString, path::PathBuf};

pub mod cmd_autorun;
pub mod powershell_profile;
pub mod unix_profile;

#[derive(Debug, Serialize)]
pub struct TerminalStatus {
    pub platform: &'static str,
    pub shims_dir: PathBuf,
    pub inherited_java: Option<PathBuf>,
    pub inherited_path_ready: bool,
    pub cmd_connect_command: Option<String>,
    pub cmd: cmd_autorun::CmdStatus,
    pub powershell: powershell_profile::PowerShellStatus,
    pub unix: unix_profile::UnixStatus,
}

pub fn session_path(store: &ConfigStore, inherited: &std::ffi::OsStr) -> Result<OsString> {
    let shims = store.home().join("shims");
    if !shims
        .join(format!("java{}", std::env::consts::EXE_SUFFIX))
        .is_file()
    {
        return Err(Error::Invalid("请先选择 JDK 并部署 Java 启动器".into()));
    }
    let mut entries = vec![shims.clone()];
    entries.extend(
        std::env::split_paths(inherited)
            .filter(|path| platform_path_key(path) != platform_path_key(&shims)),
    );
    std::env::join_paths(entries).map_err(|error| Error::Invalid(error.to_string()))
}

pub fn status(store: &ConfigStore) -> Result<TerminalStatus> {
    let shims = store.home().join("shims");
    let inherited_java = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|path| path.join(format!("java{}", std::env::consts::EXE_SUFFIX)))
        .find(|path| path.is_file());
    let inherited_path_ready = inherited_java.as_ref().is_some_and(|path| {
        path.parent().is_some_and(|directory| {
            directory
                .canonicalize()
                .ok()
                .zip(shims.canonicalize().ok())
                .is_some_and(|(a, b)| platform_path_key(&a) == platform_path_key(&b))
        })
    });
    let cmd_connect_command = if cfg!(windows) {
        shims
            .to_str()
            .filter(|text| !text.contains(['"', '%', '!', '\r', '\n']))
            .map(|text| format!("set \"PATH={text};%PATH%\""))
    } else {
        None
    };
    Ok(TerminalStatus {
        platform: std::env::consts::OS,
        shims_dir: shims,
        inherited_java,
        inherited_path_ready,
        cmd_connect_command,
        cmd: cmd_autorun::detect(store)?,
        powershell: powershell_profile::detect(store).unwrap_or_else(|error| {
            powershell_profile::PowerShellStatus {
                error: Some(error.to_string()),
                ..Default::default()
            }
        }),
        unix: unix_profile::detect(store).unwrap_or_else(|error| unix_profile::UnixStatus {
            supported: cfg!(unix),
            error: Some(error.to_string()),
            ..Default::default()
        }),
    })
}

pub fn open(store: &ConfigStore) -> Result<()> {
    #[cfg(windows)]
    {
        use std::{os::windows::process::CommandExt, process::Command};
        let config = store.load()?;
        if config.global_jdk_id.is_none() {
            return Err(Error::Invalid("请先选择默认 JDK".into()));
        }
        let path = session_path(store, &std::env::var_os("PATH").unwrap_or_default())?;
        let executable =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
                .join("System32")
                .join("cmd.exe");
        Command::new(executable)
            .args(["/D", "/K", "title JDeck Java CMD"])
            .env("PATH", path)
            .env_remove("JDECK_JAVA_VERSION")
            .current_dir(store.home())
            .creation_flags(0x00000010) // CREATE_NEW_CONSOLE: interactive terminal, not a background helper.
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = store;
        Err(Error::Invalid("此终端入口仅支持 Windows CMD".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_prepends_shims_without_changing_process_or_original_entries() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("profile"));
        let shims = store.home().join("shims");
        std::fs::create_dir_all(&shims).unwrap();
        std::fs::write(
            shims.join(format!("java{}", std::env::consts::EXE_SUFFIX)),
            "fixture",
        )
        .unwrap();
        let old_java = temp.path().join("old-jdk/bin");
        let other = temp.path().join("tools");
        let original =
            std::env::join_paths([old_java.clone(), shims.clone(), other.clone()]).unwrap();
        let process_path = std::env::var_os("PATH");
        let updated = session_path(&store, &original).unwrap();
        assert_eq!(
            std::env::split_paths(&updated).collect::<Vec<_>>(),
            vec![shims, old_java, other]
        );
        assert_eq!(session_path(&store, &updated).unwrap(), updated);
        assert_eq!(std::env::var_os("PATH"), process_path);
    }
}
