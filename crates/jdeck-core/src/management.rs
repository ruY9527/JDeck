use crate::{
    config::ConfigStore,
    model::{Config, JdkSource, Language, ProxyConfig, Theme},
    Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub jdks_dir: PathBuf,
    pub sync_system_java_home: bool,
    pub proxy: ProxyConfig,
    pub theme: Theme,
    #[serde(default)]
    pub language: Language,
    pub close_to_tray: bool,
    pub launch_at_login: bool,
}

#[derive(Debug, Serialize)]
pub struct Mutation {
    pub config: Config,
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InstallRecord {
    pub schema_version: u32,
    pub jdk_id: String,
    pub relative_home: PathBuf,
    pub package_id: String,
}

fn apply(config: &mut Config, settings: &Settings) {
    config.jdks_dir = settings.jdks_dir.clone();
    config.sync_system_java_home = settings.sync_system_java_home;
    config.proxy = settings.proxy.clone();
    config.theme = settings.theme;
    config.language = settings.language;
    config.close_to_tray = settings.close_to_tray;
    config.launch_at_login = settings.launch_at_login;
}

pub fn save_settings(
    store: &ConfigStore,
    settings: &Settings,
    executable: &Path,
    profile: &Path,
) -> Result<Config> {
    if !settings.jdks_dir.is_absolute() {
        return Err(Error::Invalid(
            "JDK storage directory must be absolute".into(),
        ));
    }
    if settings.proxy.enabled {
        let proxy = url::Url::parse(&settings.proxy.url)
            .map_err(|e| Error::Invalid(format!("Invalid proxy URL: {e}")))?;
        if !["http", "https", "socks5", "socks5h"].contains(&proxy.scheme())
            || proxy.host_str().is_none()
            || settings.proxy.url.chars().any(char::is_control)
        {
            return Err(Error::Invalid(
                "Proxy must be an HTTP, HTTPS or SOCKS5 URL with a host".into(),
            ));
        }
    }
    let before = store.load()?;
    if settings.sync_system_java_home && before.global_jdk_id.is_none() {
        return Err(Error::Invalid(
            "Select a global JDK before enabling JAVA_HOME synchronization".into(),
        ));
    }
    let auto_changed = before.launch_at_login != settings.launch_at_login;
    if auto_changed {
        crate::desktop::set_autostart(settings.launch_at_login, executable)?;
    }
    let result = (|| {
        store.update(|config| {
            apply(config, settings);
            Ok(())
        })?;
        if settings.sync_system_java_home && !before.sync_system_java_home {
            let activation =
                crate::shims::activate(store, before.global_jdk_id.as_deref().unwrap(), profile)?;
            if let Some(path) = activation.environment_backup {
                store.update(|config| {
                    config.last_environment_backup = Some(path);
                    Ok(())
                })?;
            }
        }
        store.load()
    })();
    if let Err(error) = result {
        let rollback = store.update(|config| {
            config.jdks_dir = before.jdks_dir.clone();
            config.sync_system_java_home = before.sync_system_java_home;
            config.proxy = before.proxy.clone();
            config.theme = before.theme;
            config.language = before.language;
            config.close_to_tray = before.close_to_tray;
            config.launch_at_login = before.launch_at_login;
            Ok(())
        });
        let auto_rollback = if auto_changed {
            crate::desktop::set_autostart(before.launch_at_login, executable)
        } else {
            Ok(())
        };
        if rollback.is_err() || auto_rollback.is_err() {
            return Err(Error::Invalid(format!(
                "Settings failed: {error}; rollback errors: {rollback:?}, {auto_rollback:?}"
            )));
        }
        return Err(error);
    }
    result
}

pub fn update_jdk_meta(
    store: &ConfigStore,
    id: &str,
    alias: Option<String>,
    note: Option<String>,
) -> Result<Config> {
    let normalized_alias = alias
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let normalized_note = note
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    store.update(|config| {
        if let Some(ref next_alias) = normalized_alias {
            if config
                .jdks
                .iter()
                .any(|j| j.id != id && j.alias.as_deref() == Some(next_alias.as_str()))
            {
                return Err(Error::Invalid(format!(
                    "JDK alias '{next_alias}' is already in use"
                )));
            }
        }
        let jdk = config
            .jdks
            .iter_mut()
            .find(|j| j.id == id)
            .ok_or_else(|| Error::Invalid(format!("Unknown JDK: {id}")))?;
        jdk.alias = normalized_alias;
        jdk.note = normalized_note;
        Ok(())
    })
}

pub fn remove_jdk(store: &ConfigStore, id: &str) -> Result<Mutation> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    if config.global_jdk_id.as_deref() == Some(id) || config.projects.iter().any(|p| p.jdk_id == id)
    {
        return Err(Error::Invalid(
            "The active or project-bound JDK cannot be removed".into(),
        ));
    }
    let jdk = config
        .jdks
        .iter()
        .find(|j| j.id == id)
        .ok_or_else(|| Error::Invalid("Unknown JDK".into()))?;
    let mut quarantined = None;
    if jdk.source == JdkSource::Managed {
        let storage = config.jdks_dir.canonicalize()?;
        let home = jdk.path.canonicalize()?;
        let mut owned = None;
        for root in home.ancestors() {
            if root.parent() != Some(storage.as_path()) {
                continue;
            }
            let record: InstallRecord =
                serde_json::from_slice(&fs::read(root.join(".jdeck-install.json"))?)?;
            if record.schema_version == 1
                && record.jdk_id == id
                && root.join(&record.relative_home).canonicalize()? == home
            {
                owned = Some(root.to_path_buf());
            }
        }
        let root = owned.ok_or_else(|| Error::Invalid("Cannot prove ownership inside the configured JDK storage directory; files were not removed".into()))?;
        if fs::read_link(&root).is_ok() {
            return Err(Error::Invalid(
                "Managed package root cannot be a directory link".into(),
            ));
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| Error::Invalid(e.to_string()))?
            .as_nanos();
        let trash = storage.join(format!(".jdeck-trash-{stamp}"));
        fs::rename(&root, &trash)?;
        quarantined = Some((root, trash));
    }
    let updated = store.update(|config| {
        config.jdks.retain(|jdk| jdk.id != id);
        Ok(())
    });
    match updated {
        Ok(config) => {
            let mut warnings = vec![];
            if let Some((_, trash)) = quarantined {
                if let Err(error) = fs::remove_dir_all(&trash) {
                    warnings.push(format!(
                        "JDK unregistered; quarantined files retained at {}: {error}",
                        trash.display()
                    ));
                }
            }
            Ok(Mutation { config, warnings })
        }
        Err(error) => {
            if let Some((root, trash)) = quarantined {
                fs::rename(trash, root)?;
            }
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Jdk;

    fn settings(config: &Config) -> Settings {
        Settings {
            jdks_dir: config.jdks_dir.clone(),
            sync_system_java_home: false,
            proxy: config.proxy.clone(),
            theme: Theme::Dark,
            language: Language::EnUs,
            close_to_tray: false,
            launch_at_login: false,
        }
    }

    #[test]
    fn settings_migrate_and_preserve_jdks_with_monotonic_revision() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        let before = store.initialize().unwrap();
        let updated =
            save_settings(&store, &settings(&before), Path::new("unused"), temp.path()).unwrap();
        assert_eq!(updated.jdks, before.jdks);
        assert!(updated.revision > before.revision);
        assert_eq!(updated.theme, Theme::Dark);
        assert_eq!(updated.language, Language::EnUs);
        assert!(!updated.close_to_tray);
        let mut invalid = settings(&updated);
        invalid.proxy.enabled = true;
        invalid.proxy.url = "http://".into();
        assert!(save_settings(&store, &invalid, Path::new("unused"), temp.path()).is_err());
        assert_eq!(store.load().unwrap(), updated);
    }

    #[test]
    fn removing_imported_records_preserves_files_and_rejects_active_jdk() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let home = temp.path().join("external");
        fs::create_dir(&home).unwrap();
        fs::write(home.join("keep"), "user data").unwrap();
        store
            .update(|config| {
                config.jdks.push(Jdk {
                    id: "jdk".into(),
                    name: "test".into(),
                    version: "21".into(),
                    major_version: 21,
                    vendor: "test".into(),
                    arch: "x86_64".into(),
                    path: home.clone(),
                    source: JdkSource::Imported,
                    size_bytes: 0,
                    alias: None,
                    note: None,
                });
                config.global_jdk_id = Some("jdk".into());
                Ok(())
            })
            .unwrap();
        assert!(remove_jdk(&store, "jdk").is_err());
        store
            .update(|config| {
                config.global_jdk_id = None;
                Ok(())
            })
            .unwrap();
        assert!(remove_jdk(&store, "jdk").unwrap().config.jdks.is_empty());
        assert!(home.join("keep").is_file());
    }

    #[test]
    fn update_jdk_meta_sets_validates_uniqueness_and_clears() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let h1 = temp.path().join("jdk1");
        let h2 = temp.path().join("jdk2");
        fs::create_dir(&h1).unwrap();
        fs::create_dir(&h2).unwrap();
        store
            .update(|config| {
                for (id, path) in [("j1", h1.clone()), ("j2", h2.clone())] {
                    config.jdks.push(Jdk {
                        id: id.into(),
                        name: id.into(),
                        version: "21".into(),
                        major_version: 21,
                        vendor: "test".into(),
                        arch: "x86_64".into(),
                        path,
                        source: JdkSource::Imported,
                        size_bytes: 0,
                        alias: None,
                        note: None,
                    });
                }
                Ok(())
            })
            .unwrap();
        let updated = update_jdk_meta(
            &store,
            "j1",
            Some("  work  ".into()),
            Some(" primary ".into()),
        )
        .unwrap();
        assert_eq!(updated.jdks[0].alias.as_deref(), Some("work"));
        assert_eq!(updated.jdks[0].note.as_deref(), Some("primary"));
        // Duplicate alias on another JDK is rejected.
        assert!(update_jdk_meta(&store, "j2", Some("work".into()), None).is_err());
        // Blank strings clear alias and note.
        let cleared = update_jdk_meta(&store, "j1", Some("  ".into()), None).unwrap();
        assert_eq!(cleared.jdks[0].alias, None);
        assert_eq!(cleared.jdks[0].note, None);
    }
}
