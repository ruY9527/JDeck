use crate::{
    config::ConfigStore,
    environment::{self, EnvironmentReceipt},
    model::Config,
    selection::{JAVA_TOOLS, SHIM_TOOLS, V04_SHIM_TOOLS},
    Error, Result,
};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Serialize)]
pub struct Deployment {
    pub changed: bool,
    pub directory: PathBuf,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Activation {
    pub config: Config,
    pub warnings: Vec<String>,
    pub environment_backup: Option<PathBuf>,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    schema_version: u32,
    tools: Vec<String>,
    #[serde(default)]
    cli: bool,
}

pub(crate) fn operation_lock(store: &ConfigStore) -> Result<fs::File> {
    if !store.home().is_absolute() {
        return Err(Error::Invalid("JDeck home must be absolute".into()));
    }
    fs::create_dir_all(store.home())?;
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(store.home().join("integration.lock"))?;
    file.lock_exclusive()?;
    Ok(file)
}

fn executable_name(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}
fn companion_cli(executable: &Path) -> Option<PathBuf> {
    let directory = executable.parent()?;
    [
        directory.join("jdeck-cli"),
        directory.join(executable_name("jdeck-cli")),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
}

fn tools() -> Vec<String> {
    SHIM_TOOLS
        .iter()
        .map(|name| executable_name(name))
        .collect()
}

/// Manifests written before Maven support listed only Java tools; accepting
/// them lets `deploy` perform a seamless in-place upgrade.
fn legacy_tools() -> Vec<String> {
    JAVA_TOOLS
        .iter()
        .map(|name| executable_name(name))
        .collect()
}

/// Manifests written before Gradle support (v0.4) listed 14 tools; accepting
/// them lets `deploy` perform a seamless in-place upgrade.
fn v04_tools() -> Vec<String> {
    V04_SHIM_TOOLS
        .iter()
        .map(|name| executable_name(name))
        .collect()
}

fn validate_shim_directory(directory: &Path) -> Result<()> {
    if fs::read_link(directory).is_ok() {
        return Err(Error::Invalid(
            "Shim directory must not be a directory link".into(),
        ));
    }
    let manifest: Manifest =
        serde_json::from_slice(&fs::read(directory.join(".jdeck-shims.json"))?)?;
    if manifest.schema_version != 1
        || (manifest.tools != tools()
            && manifest.tools != v04_tools()
            && manifest.tools != legacy_tools())
    {
        return Err(Error::Invalid(
            "Unrecognized shim deployment manifest".into(),
        ));
    }
    let mut allowed: Vec<String> = tools()
        .into_iter()
        .chain([executable_name("jdeck-shim"), ".jdeck-shims.json".into()])
        .collect();
    if manifest.cli {
        allowed.push(executable_name("jdeck"));
    }
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if !allowed
            .iter()
            .any(|name| entry.file_name() == std::ffi::OsStr::new(name))
            || entry.file_type()?.is_dir()
        {
            return Err(Error::Invalid(format!(
                "Refusing to replace/delete unknown shim-directory entry: {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

fn remove_shim_directory(directory: &Path) -> Result<()> {
    validate_shim_directory(directory)?;
    // Delete only recognized files; never recursively traverse a user directory/link.
    for entry in fs::read_dir(directory)? {
        fs::remove_file(entry?.path())?;
    }
    fs::remove_dir(directory)?;
    Ok(())
}

pub fn deploy(store: &ConfigStore, executable: &Path) -> Result<Deployment> {
    let _lock = operation_lock(store)?;
    let executable = executable.canonicalize()?;
    if !executable.is_file() || executable.metadata()?.len() == 0 {
        return Err(Error::Invalid("Shim executable is missing or empty".into()));
    }
    let mut cli = companion_cli(&executable)
        .map(|path| path.canonicalize())
        .transpose()?;
    if let Some(path) = &cli {
        if path.metadata()?.len() == 0 {
            return Err(Error::Invalid("CLI executable is empty".into()));
        }
    }
    let directory = store.home().join("shims");
    if fs::symlink_metadata(&directory).is_ok() {
        if fs::symlink_metadata(&directory)?.file_type().is_symlink() {
            return Err(Error::Invalid(
                "Shim directory must not be a symlink".into(),
            ));
        }
        validate_shim_directory(&directory)?;
        let manifest: Manifest =
            serde_json::from_slice(&fs::read(directory.join(".jdeck-shims.json"))?)?;
        if cli.is_none() && manifest.cli {
            cli = Some(directory.join(executable_name("jdeck")).canonicalize()?);
        }
        let bytes = fs::read(&executable)?;
        let all_files: Vec<String> = std::iter::once(executable_name("jdeck-shim"))
            .chain(tools())
            .collect();
        let shims_match = all_files
            .iter()
            .all(|name| fs::read(directory.join(name)).is_ok_and(|existing| existing == bytes));
        let cli_matches = match &cli {
            Some(source) => {
                manifest.cli
                    && fs::read(directory.join(executable_name("jdeck")))
                        .is_ok_and(|existing| fs::read(source).is_ok_and(|bytes| existing == bytes))
            }
            None => !manifest.cli,
        };
        if shims_match && cli_matches {
            return Ok(Deployment {
                changed: false,
                directory,
                warnings: vec![],
            });
        }
    }
    let stage = tempfile::Builder::new()
        .prefix(".shims-stage-")
        .tempdir_in(store.home())?;
    let master = stage.path().join(executable_name("jdeck-shim"));
    fs::copy(executable, &master)?;
    if let Some(source) = &cli {
        fs::copy(source, stage.path().join(executable_name("jdeck")))?;
    }
    for name in SHIM_TOOLS {
        let destination = stage.path().join(executable_name(name));
        #[cfg(target_os = "windows")]
        if fs::hard_link(&master, &destination).is_err() {
            fs::copy(&master, &destination)?;
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(executable_name("jdeck-shim"), &destination)?;
    }
    fs::write(
        stage.path().join(".jdeck-shims.json"),
        serde_json::to_vec_pretty(&Manifest {
            schema_version: 1,
            tools: tools(),
            cli: cli.is_some(),
        })?,
    )?;
    let backup = unique_path(store.home(), ".shims-previous")?;
    let existed = directory.exists();
    if existed {
        fs::rename(&directory, &backup)?;
    }
    if let Err(error) = fs::rename(stage.path(), &directory) {
        if existed {
            if let Err(rollback) = fs::rename(&backup, &directory) {
                return Err(Error::Invalid(format!("Shim deployment failed: {error}; rollback failed: {rollback}. Previous deployment: {}", backup.display())));
            }
        }
        return Err(error.into());
    }
    let mut warnings = vec![];
    if existed {
        if let Err(error) = remove_shim_directory(&backup) {
            warnings.push(format!(
                "New shims installed; old files retained at {}: {error}",
                backup.display()
            ));
        }
    }
    Ok(Deployment {
        changed: true,
        directory,
        warnings,
    })
}

fn unique_path(home: &Path, prefix: &str) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| Error::Invalid(e.to_string()))?
        .as_nanos();
    Ok(home.join(format!("{prefix}-{}-{stamp}", std::process::id())))
}

struct LinkChange {
    current: PathBuf,
    backup: Option<PathBuf>,
    changed: bool,
}

impl LinkChange {
    fn prepare(home: &Path, target: &Path) -> Result<Self> {
        let current = home.join("current");
        let old = match fs::read_link(&current) {
            Ok(path) => Some(path),
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && fs::symlink_metadata(&current).is_err() =>
            {
                None
            }
            Err(e) => {
                return Err(Error::Invalid(format!(
                    "Refusing to replace a real/non-link current path: {}: {e}",
                    current.display()
                )))
            }
        };
        if old.as_ref().is_some_and(|old| {
            old.canonicalize()
                .is_ok_and(|old| target.canonicalize().is_ok_and(|target| old == target))
        }) {
            return Ok(Self {
                current,
                backup: None,
                changed: false,
            });
        }
        let next = unique_path(home, ".current-next")?;
        environment::create_directory_link(target, &next)?;
        let backup = if old.is_some() {
            Some(unique_path(home, ".current-previous")?)
        } else {
            None
        };
        if let Some(backup) = &backup {
            if let Err(error) = fs::rename(&current, backup) {
                let _ = environment::remove_directory_link(&next);
                return Err(error.into());
            }
        }
        if let Err(error) = fs::rename(&next, &current) {
            let _ = environment::remove_directory_link(&next);
            if let Some(backup) = &backup {
                if let Err(rollback) = fs::rename(backup, &current) {
                    return Err(Error::Invalid(format!("Current link update failed: {error}; rollback failed: {rollback}. Old link: {}", backup.display())));
                }
            }
            return Err(error.into());
        }
        Ok(Self {
            current,
            backup,
            changed: true,
        })
    }

    fn rollback(self) -> Result<()> {
        if self.changed {
            environment::remove_directory_link(&self.current)?;
            if let Some(backup) = self.backup {
                fs::rename(backup, self.current)?;
            }
        }
        Ok(())
    }

    fn commit(self) -> Vec<String> {
        if let Some(backup) = self.backup {
            if let Err(error) = environment::remove_directory_link(&backup) {
                return vec![format!(
                    "Old current link retained at {}: {error}",
                    backup.display()
                )];
            }
        }
        vec![]
    }
}

pub fn install_environment(store: &ConfigStore, profile_home: &Path) -> Result<EnvironmentReceipt> {
    let _lock = operation_lock(store)?;
    validate_shim_directory(&store.home().join("shims"))?;
    let config = store.load()?;
    if config.sync_system_java_home && !store.home().join("current").is_dir() {
        return Err(Error::Invalid(
            "Select a working global JDK before enabling JAVA_HOME synchronization".into(),
        ));
    }
    environment::install_locked(store, profile_home, config.sync_system_java_home)
}

pub fn activate(store: &ConfigStore, id: &str, profile_home: &Path) -> Result<Activation> {
    activate_with_link(store, id, profile_home, false, LinkChange::prepare)
}

/// The GUI may use shims without a fixed JAVA_HOME when creating a *new* current
/// link is denied. The strict activation API above still requires a real link.
pub fn activate_for_desktop(
    store: &ConfigStore,
    id: &str,
    profile_home: &Path,
) -> Result<Activation> {
    activate_with_link(store, id, profile_home, true, LinkChange::prepare)
}

fn activate_with_link(
    store: &ConfigStore,
    id: &str,
    profile_home: &Path,
    allow_shim_only: bool,
    prepare_link: impl FnOnce(&Path, &Path) -> Result<LinkChange>,
) -> Result<Activation> {
    let _lock = operation_lock(store)?;
    let config = store.load()?;
    if config.sync_system_java_home {
        validate_shim_directory(&store.home().join("shims"))?;
    }
    let jdk = config
        .jdks
        .iter()
        .find(|jdk| jdk.id == id)
        .ok_or_else(|| Error::Invalid(format!("Unknown JDK ID: {id}")))?;
    let inspected = crate::scan::inspect(&jdk.path, jdk.source.clone())?;
    let (link, current_link_warning) = match prepare_link(store.home(), &inspected.path) {
        Ok(link) => (Some(link), None),
        Err(error) if allow_shim_only && may_activate_without_current(store, &config, &error) => {
            let warning = "Java 已通过原生 Shim 启用，但 Windows 拒绝创建 current 目录联接，固定 JAVA_HOME 路径尚未就绪。终端需将 JDeck shims 加入 PATH；IDE 请暂时选择实际 JDK 目录。可从常规 PowerShell 或资源管理器启动 JDeck 后重试。";
            (None, Some(warning.to_owned()))
        }
        Err(error) => return Err(error),
    };
    let receipt = if config.sync_system_java_home {
        match environment::install_locked(store, profile_home, true) {
            Ok(receipt) => Some(receipt),
            Err(error) => {
                return match link.unwrap().rollback() {
                    Ok(()) => Err(error),
                    Err(rollback) => Err(Error::Invalid(format!(
                        "Activation failed: {error}; current-link rollback failed: {rollback}"
                    ))),
                }
            }
        }
    } else {
        None
    };
    let updated = store.update(|config| {
        let current = config
            .jdks
            .iter()
            .find(|jdk| jdk.id == id)
            .ok_or_else(|| Error::Invalid("JDK was removed during activation".into()))?;
        if current.path.canonicalize()? != inspected.path.canonicalize()? {
            return Err(Error::Invalid(
                "JDK path changed during activation; retry".into(),
            ));
        }
        config.global_jdk_id = Some(id.into());
        config.current_link_warning = current_link_warning;
        Ok(())
    });
    match updated {
        Ok(config) => {
            let mut warnings = link.map(LinkChange::commit).unwrap_or_default();
            let environment_backup = receipt
                .as_ref()
                .and_then(|receipt| receipt.backup_path.clone());
            if let Some(receipt) = receipt {
                warnings.extend(receipt.warnings);
            }
            Ok(Activation {
                config,
                warnings,
                environment_backup,
            })
        }
        Err(error) => {
            let mut failures = vec![error.to_string()];
            if let Some(path) = receipt.and_then(|receipt| receipt.backup_path) {
                if let Err(e) = environment::restore_locked(store, &path) {
                    failures.push(format!("Environment rollback: {e}"));
                }
            }
            if let Some(link) = link {
                if let Err(e) = link.rollback() {
                    failures.push(format!("Current-link rollback: {e}"));
                }
            }
            Err(Error::Invalid(failures.join("; ")))
        }
    }
}

fn may_activate_without_current(store: &ConfigStore, config: &Config, error: &Error) -> bool {
    // Never leave a formerly working fixed path pointing at the previous JDK,
    // replace user data, or bypass an explicitly requested JAVA_HOME operation.
    !config.sync_system_java_home
        && matches!(fs::symlink_metadata(store.home().join("current")), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        && matches!(error, Error::DirectoryLink { source, .. } if source.kind() == std::io::ErrorKind::PermissionDenied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn denied_link(_: &Path, path: &Path) -> Result<LinkChange> {
        Err(Error::DirectoryLink {
            operation: "test permission denial",
            path: path.into(),
            source: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
        })
    }
    fn fixture_store(root: &Path) -> (ConfigStore, String) {
        let store = ConfigStore::new(root.join("profile"));
        store.initialize().unwrap();
        let home = root.join("jdk");
        fs::create_dir_all(home.join("bin")).unwrap();
        fs::create_dir(home.join("lib")).unwrap();
        for tool in ["java", "javac"] {
            fs::write(home.join("bin").join(executable_name(tool)), "fixture").unwrap();
        }
        fs::write(home.join("lib/modules"), "fixture").unwrap();
        fs::write(
            home.join("release"),
            format!(
                "JAVA_VERSION=\"21\"\nIMPLEMENTOR=\"test\"\nOS_ARCH=\"{}\"\n",
                std::env::consts::ARCH
            ),
        )
        .unwrap();
        let id = crate::scan::import(&store, &home).unwrap().jdks[0]
            .id
            .clone();
        (store, id)
    }

    #[test]
    fn desktop_can_activate_shims_when_only_optional_new_link_is_denied() {
        let temp = tempfile::tempdir().unwrap();
        let (store, id) = fixture_store(temp.path());
        let activation = activate_with_link(&store, &id, temp.path(), true, denied_link).unwrap();
        assert_eq!(
            activation.config.global_jdk_id.as_deref(),
            Some(id.as_str())
        );
        assert!(activation.config.current_link_warning.is_some());
        assert_eq!(store.load().unwrap(), activation.config);
        assert!(fs::symlink_metadata(store.home().join("current")).is_err());
        assert!(activation.environment_backup.is_none());
        let config = crate::selection::load_config(store.home()).unwrap();
        assert_eq!(
            crate::selection::resolve(&config, temp.path(), None)
                .unwrap()
                .jdk
                .id,
            id
        );
    }

    #[test]
    fn denied_link_still_blocks_strict_activation_and_java_home_sync() {
        let temp = tempfile::tempdir().unwrap();
        let (store, id) = fixture_store(temp.path());
        let before = store.load().unwrap();
        assert!(activate_with_link(&store, &id, temp.path(), false, denied_link).is_err());
        assert_eq!(store.load().unwrap(), before);
        let source = temp.path().join(executable_name("fixture"));
        fs::write(&source, "launcher").unwrap();
        deploy(&store, &source).unwrap();
        let before = store
            .update(|config| {
                config.sync_system_java_home = true;
                Ok(())
            })
            .unwrap();
        assert!(activate_with_link(&store, &id, temp.path(), true, denied_link).is_err());
        assert_eq!(store.load().unwrap(), before);
    }

    #[test]
    fn desktop_fallback_rejects_existing_current_and_other_errors() {
        let temp = tempfile::tempdir().unwrap();
        let (store, id) = fixture_store(temp.path());
        let before = store.load().unwrap();
        let current = store.home().join("current");
        fs::create_dir(&current).unwrap();
        fs::write(current.join("keep"), "user data").unwrap();
        assert!(activate_with_link(&store, &id, temp.path(), true, denied_link).is_err());
        assert_eq!(
            fs::read_to_string(current.join("keep")).unwrap(),
            "user data"
        );
        assert_eq!(store.load().unwrap(), before);
        assert!(!may_activate_without_current(
            &store,
            &before,
            &Error::Invalid("bad link".into())
        ));
        assert!(
            activate_with_link(&store, &id, temp.path(), true, |_, _| Err(Error::Io(
                std::io::Error::from(std::io::ErrorKind::PermissionDenied)
            )))
            .is_err()
        );
    }

    #[test]
    fn failed_activation_preserves_config_and_real_current_directory() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let home = temp.path().join("jdk");
        fs::create_dir_all(home.join("bin")).unwrap();
        fs::create_dir_all(home.join("lib")).unwrap();
        for tool in ["java", "javac"] {
            fs::write(
                home.join("bin").join(executable_name(tool)),
                "metadata-only fixture",
            )
            .unwrap();
        }
        fs::write(home.join("lib/modules"), "image fixture").unwrap();
        fs::write(
            home.join("release"),
            "JAVA_VERSION=\"21\"\nIMPLEMENTOR=\"test\"\nOS_ARCH=\"x86_64\"\n",
        )
        .unwrap();
        let config = crate::scan::import(&store, &home).unwrap();
        fs::create_dir(store.home().join("current")).unwrap();
        fs::write(store.home().join("current/user-data"), "keep").unwrap();
        assert!(activate(&store, &config.jdks[0].id, temp.path()).is_err());
        assert_eq!(store.load().unwrap(), config);
        assert!(store.home().join("current/user-data").is_file());
    }

    #[test]
    fn current_link_can_commit_rollback_and_reject_real_directories() {
        let temp = tempfile::tempdir().unwrap();
        let a = temp.path().join("jdk-a");
        let b = temp.path().join("jdk-b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        fs::write(a.join("keep"), "target data").unwrap();
        LinkChange::prepare(temp.path(), &a).unwrap().commit();
        assert_eq!(
            temp.path().join("current").canonicalize().unwrap(),
            a.canonicalize().unwrap()
        );
        LinkChange::prepare(temp.path(), &b)
            .unwrap()
            .rollback()
            .unwrap();
        assert_eq!(
            temp.path().join("current").canonicalize().unwrap(),
            a.canonicalize().unwrap()
        );
        LinkChange::prepare(temp.path(), &b).unwrap().commit();
        assert!(a.join("keep").is_file());
        environment::remove_directory_link(&temp.path().join("current")).unwrap();
        fs::create_dir(temp.path().join("current")).unwrap();
        assert!(LinkChange::prepare(temp.path(), &a).is_err());
        assert!(temp.path().join("current").is_dir());
    }

    #[test]
    fn deployment_installs_and_updates_the_companion_cli() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        let shim = temp.path().join(executable_name("jdeck-shim"));
        let cli = temp.path().join(executable_name("jdeck-cli"));
        fs::write(&shim, "shim fixture").unwrap();
        fs::write(&cli, "cli fixture").unwrap();
        assert!(deploy(&store, &shim).unwrap().changed);
        let deployed = store.home().join("shims").join(executable_name("jdeck"));
        assert_eq!(fs::read(&deployed).unwrap(), b"cli fixture");
        assert!(!deploy(&store, &shim).unwrap().changed);
        fs::write(&cli, "cli updated").unwrap();
        assert!(deploy(&store, &shim).unwrap().changed);
        assert_eq!(fs::read(&deployed).unwrap(), b"cli updated");
        fs::remove_file(&cli).unwrap();
        assert!(!deploy(&store, &shim).unwrap().changed);
        assert_eq!(fs::read(&deployed).unwrap(), b"cli updated");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn deployment_accepts_extensionless_tauri_cli_resources() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        let shim = temp.path().join("jdeck-shim");
        fs::write(&shim, "packaged shim").unwrap();
        fs::write(temp.path().join("jdeck-cli"), "packaged cli").unwrap();
        deploy(&store, &shim).unwrap();
        assert_eq!(
            fs::read(store.home().join("shims/jdeck.exe")).unwrap(),
            b"packaged cli"
        );
    }

    #[test]
    fn deployment_is_idempotent_and_protects_unknown_files() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        let source = temp.path().join(executable_name("fixture"));
        fs::write(&source, "deployment fixture").unwrap();
        assert!(deploy(&store, &source).unwrap().changed);
        assert!(!deploy(&store, &source).unwrap().changed);
        fs::write(&source, "deployment fixture updated").unwrap();
        assert!(deploy(&store, &source).unwrap().changed);
        assert_eq!(
            fs::read(store.home().join("shims").join(executable_name("java"))).unwrap(),
            b"deployment fixture updated"
        );
        for name in JAVA_TOOLS {
            assert!(store
                .home()
                .join("shims")
                .join(executable_name(name))
                .is_file());
        }
        fs::write(store.home().join("shims/user-file.txt"), "keep").unwrap();
        assert!(deploy(&store, &source).is_err());
        assert_eq!(
            fs::read_to_string(store.home().join("shims/user-file.txt")).unwrap(),
            "keep"
        );
    }
}
