use jdeck_core::{
    config::ConfigStore,
    gradle::{GradleCacheDir, GradleCatalogEntry, GradleInstall, GradleProgress, GradleStatus},
    jvm::JvmProcess,
    maven::{
        MavenBackup, MavenCatalogEntry, MavenInstall, MavenProgress, MavenStaleReport, MavenStatus,
        MirrorPreset,
    },
    model::Config,
    projects::{ProjectInspection, ProjectListItem},
    scan::{self, ScanReport},
    snapshot::{ApplyOptions, ApplyResult, Snapshot, SnapshotPreview},
    updater::UpdateCheckResult,
};
use tauri::{Emitter, Manager};

pub(crate) async fn blocking<T: Send + 'static>(
    operation: impl FnOnce() -> jdeck_core::Result<T> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

pub(crate) fn profile_home(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().home_dir().map_err(|e| e.to_string())
}

pub(crate) fn shim_source(app: &tauri::AppHandle) -> jdeck_core::Result<std::path::PathBuf> {
    if let Ok(directory) = app.path().resource_dir() {
        let source = directory.join("jdeck-shim");
        if source.is_file() {
            return Ok(source);
        }
    }
    #[cfg(debug_assertions)]
    {
        let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("target/release")
            .join(format!("jdeck-shim{}", std::env::consts::EXE_SUFFIX));
        if source.is_file() {
            return Ok(source);
        }
    }
    Err(jdeck_core::Error::Invalid(
        "Native Java launcher is missing. Reinstall JDeck or prepare the desktop resources".into(),
    ))
}

pub(crate) fn apply_config(app: &tauri::AppHandle, config: &Config) {
    if let Some(window) = app.get_webview_window("main") {
        let theme = match config.theme {
            jdeck_core::model::Theme::System => None,
            jdeck_core::model::Theme::Light => Some(tauri::Theme::Light),
            jdeck_core::model::Theme::Dark => Some(tauri::Theme::Dark),
        };
        let _ = window.set_theme(theme);
    }
    let _ = app.emit("config-changed", config);
    if let Err(error) = crate::tray::refresh(app, config) {
        let _ = app.emit("operation-error", error.to_string());
    }
}

pub(crate) fn notify(app: &tauri::AppHandle, _config: &Config) {
    // Mutations finish on worker threads in a different order from their commits.
    // Apply the latest persisted state on the UI thread to keep native menus and
    // window decorations in sync as well as the revision-aware React store.
    let handle = app.clone();
    if let Err(error) = app.run_on_main_thread(move || match handle.state::<ConfigStore>().load() {
        Ok(config) => apply_config(&handle, &config),
        Err(error) => {
            let _ = handle.emit("operation-error", error.to_string());
        }
    }) {
        let _ = app.emit("operation-error", error.to_string());
    }
}

pub(crate) fn activate(app: &tauri::AppHandle, id: &str) -> Result<Config, String> {
    let store = app.state::<ConfigStore>();
    jdeck_core::shims::deploy(&store, &shim_source(app).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let activation = jdeck_core::shims::activate_for_desktop(&store, id, &profile_home(app)?)
        .map_err(|e| e.to_string())?;
    let config = if let Some(path) = activation.environment_backup {
        store
            .update(|config| {
                config.last_environment_backup = Some(path);
                Ok(())
            })
            .map_err(|e| e.to_string())?
    } else {
        activation.config
    };
    for warning in activation.warnings {
        let _ = app.emit("operation-error", warning);
    }
    notify(app, &config);
    Ok(config)
}

#[tauri::command]
pub fn load_config(store: tauri::State<'_, ConfigStore>) -> Result<Config, String> {
    store.load().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_projects(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<ProjectListItem>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::projects::list_projects(&store)).await
}

#[tauri::command]
pub async fn inspect_project(path: std::path::PathBuf) -> Result<ProjectInspection, String> {
    blocking(move || jdeck_core::projects::inspect_project(path)).await
}

#[tauri::command]
pub async fn bind_project(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    jdk_id: String,
    write_version_file: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project(
            &store,
            path,
            &jdk_id,
            write_version_file.unwrap_or(false),
        )
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn bind_project_maven(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    maven_id: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project_maven(&store, path, maven_id.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn bind_project_gradle(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    gradle_id: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::bind_project_gradle(&store, path, gradle_id.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn unbind_project(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
    remove_version_file: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::projects::unbind_project(&store, path, remove_version_file.unwrap_or(false))
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn maven_status(app: tauri::AppHandle) -> Result<MavenStatus, String> {
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::inspect_maven(&profile)).await
}

#[tauri::command]
pub async fn update_maven_settings(
    app: tauri::AppHandle,
    preset: Option<MirrorPreset>,
    local_repository: Option<std::path::PathBuf>,
) -> Result<MavenStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || {
        jdeck_core::maven::update_maven_settings(&store, &profile, preset, local_repository)
    })
    .await
}

#[tauri::command]
pub async fn list_maven_backups(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<MavenBackup>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::maven::list_maven_backups(&store)).await
}

#[tauri::command]
pub async fn restore_maven_backup(
    app: tauri::AppHandle,
    id: String,
) -> Result<MavenStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::restore_maven_backup(&store, &profile, &id)).await
}

#[tauri::command]
pub async fn list_mavens(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<MavenInstall>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::maven::list_mavens(&store)).await
}

#[tauri::command]
pub async fn active_maven(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Option<MavenInstall>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::maven::active_maven(&store)).await
}

#[tauri::command]
pub fn maven_catalog() -> Vec<MavenCatalogEntry> {
    jdeck_core::maven::maven_catalog()
}

#[tauri::command]
pub async fn import_maven(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::maven::import_maven(&store, &path)?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn install_maven(
    app: tauri::AppHandle,
    version: String,
    use_mirror: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let cancel = app.state::<crate::jobs::Runtime>().begin_maven_install()?;
    let guard = crate::jobs::MavenInstallGuard::new(app.clone());
    let handle = app.clone();
    let config = blocking(move || {
        let _guard = guard;
        jdeck_core::maven::install_maven(
            &store,
            &version,
            use_mirror.unwrap_or(false),
            &cancel,
            |progress: MavenProgress| {
                let _ = handle.emit("maven-install-progress", progress);
            },
        )?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub fn cancel_maven_install(runtime: tauri::State<'_, crate::jobs::Runtime>) -> Result<(), String> {
    let handle = runtime
        .maven_install_handle()
        .ok_or_else(|| "no Maven installation is running".to_string())?;
    handle.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn activate_maven(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|e| e.to_string())?;
    let config = blocking(move || {
        jdeck_core::shims::deploy(&store, &source)?;
        jdeck_core::maven::activate_maven(&store, &id)
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn remove_maven(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::maven::remove_maven(&store, &id)?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn open_maven_directory(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let config = app
        .state::<ConfigStore>()
        .load()
        .map_err(|error| error.to_string())?;
    let path = config
        .mavens
        .into_iter()
        .find(|maven| maven.id == id)
        .ok_or_else(|| "Unknown Maven".to_string())?
        .path;
    blocking(move || {
        if !path.is_dir() {
            return Err(jdeck_core::Error::Invalid(
                "Maven directory is missing".into(),
            ));
        }
        jdeck_core::desktop::open_directory(&path)
    })
    .await
}

#[tauri::command]
pub async fn gradle_status(
    app: tauri::AppHandle,
    store: tauri::State<'_, ConfigStore>,
) -> Result<GradleStatus, String> {
    let store = store.inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::gradle::inspect_gradle(&profile, &store)).await
}

#[tauri::command]
pub async fn apply_gradle_mirror(
    app: tauri::AppHandle,
    preset: MirrorPreset,
) -> Result<GradleStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::gradle::apply_gradle_mirror(&store, &profile, preset)).await
}

#[tauri::command]
pub async fn restore_gradle_backup(
    app: tauri::AppHandle,
    id: String,
) -> Result<GradleStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::gradle::restore_gradle_backup(&store, &profile, &id)).await
}

#[tauri::command]
pub async fn list_gradles(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<GradleInstall>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::gradle::list_gradles(&store)).await
}

#[tauri::command]
pub async fn active_gradle(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Option<GradleInstall>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::gradle::active_gradle(&store)).await
}

#[tauri::command]
pub fn gradle_catalog() -> Vec<GradleCatalogEntry> {
    jdeck_core::gradle::gradle_catalog()
}

#[tauri::command]
pub async fn import_gradle(
    app: tauri::AppHandle,
    path: std::path::PathBuf,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::gradle::import_gradle(&store, &path)?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn install_gradle(
    app: tauri::AppHandle,
    version: String,
    use_mirror: Option<bool>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let cancel = app.state::<crate::jobs::Runtime>().begin_gradle_install()?;
    let guard = crate::jobs::GradleInstallGuard::new(app.clone());
    let handle = app.clone();
    let config = blocking(move || {
        let _guard = guard;
        jdeck_core::gradle::install_gradle(
            &store,
            &version,
            use_mirror.unwrap_or(false),
            &cancel,
            |progress: GradleProgress| {
                let _ = handle.emit("gradle-install-progress", progress);
            },
        )?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub fn cancel_gradle_install(
    runtime: tauri::State<'_, crate::jobs::Runtime>,
) -> Result<(), String> {
    let handle = runtime
        .gradle_install_handle()
        .ok_or_else(|| "no Gradle installation is running".to_string())?;
    handle.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn activate_gradle(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|e| e.to_string())?;
    let config = blocking(move || {
        jdeck_core::shims::deploy(&store, &source)?;
        jdeck_core::gradle::activate_gradle(&store, &id)
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn remove_gradle(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::gradle::remove_gradle(&store, &id)?;
        store.load()
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn open_gradle_directory(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let config = app
        .state::<ConfigStore>()
        .load()
        .map_err(|error| error.to_string())?;
    let path = config
        .gradles
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| "Unknown Gradle".to_string())?
        .path;
    blocking(move || {
        if !path.is_dir() {
            return Err(jdeck_core::Error::Invalid(
                "Gradle directory is missing".into(),
            ));
        }
        jdeck_core::desktop::open_directory(&path)
    })
    .await
}

#[tauri::command]
pub async fn scan_maven_stale_files(app: tauri::AppHandle) -> Result<MavenStaleReport, String> {
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::scan_maven_stale_files(&profile)).await
}

#[tauri::command]
pub async fn clean_maven_stale_files(app: tauri::AppHandle) -> Result<MavenStaleReport, String> {
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::clean_maven_stale_files(&profile)).await
}

#[tauri::command]
pub async fn list_gradle_cache_dirs(app: tauri::AppHandle) -> Result<Vec<GradleCacheDir>, String> {
    let profile = profile_home(&app)?;
    blocking(move || {
        let (home, _) = jdeck_core::gradle::gradle_home(&profile);
        jdeck_core::gradle::list_gradle_cache_dirs(&home)
    })
    .await
}

#[tauri::command]
pub async fn clean_gradle_cache_dir(app: tauri::AppHandle, name: String) -> Result<u64, String> {
    let profile = profile_home(&app)?;
    blocking(move || {
        let (home, _) = jdeck_core::gradle::gradle_home(&profile);
        jdeck_core::gradle::clean_gradle_cache_dir(&home, &name)
    })
    .await
}

#[tauri::command]
pub async fn check_for_updates(app: tauri::AppHandle) -> Result<UpdateCheckResult, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let cancel = {
        let runtime = app.state::<crate::jobs::Runtime>();
        runtime.begin_update_check()?
    };
    let guard = crate::jobs::UpdateGuard::new(app.clone());
    blocking(move || {
        let _guard = guard;
        let proxy = store.load()?.proxy;
        jdeck_core::updater::check_for_updates(
            &proxy,
            &cancel,
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
        )
    })
    .await
}

#[tauri::command]
pub fn cancel_update_check(runtime: tauri::State<'_, crate::jobs::Runtime>) -> Result<(), String> {
    let update = runtime
        .update_check_handle()
        .ok_or_else(|| "no update check is running".to_string())?;
    update.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    blocking(move || jdeck_core::updater::open_external_url(&url)).await
}

#[tauri::command]
pub fn terminal_status(
    store: tauri::State<'_, ConfigStore>,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    jdeck_core::terminal::status(&store).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn open_project_directory(path: std::path::PathBuf) -> Result<(), String> {
    blocking(move || {
        if !path.is_absolute() || !path.is_dir() {
            return Err(jdeck_core::Error::Invalid(
                "Project directory is missing".into(),
            ));
        }
        jdeck_core::desktop::open_directory(&path)
    })
    .await
}

#[tauri::command]
pub async fn install_cmd_autorun(
    app: tauri::AppHandle,
    replace_other: Option<bool>,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|error| error.to_string())?;
    let outcome = blocking(move || {
        jdeck_core::terminal::cmd_autorun::install(&store, &source, replace_other.unwrap_or(false))
    })
    .await?;
    for warning in outcome.warnings {
        let _ = app.emit("operation-error", warning);
    }
    let status = jdeck_core::terminal::status(&app.state::<ConfigStore>())
        .map_err(|error| error.to_string())?;
    Ok(status)
}

#[tauri::command]
pub async fn remove_cmd_autorun(
    app: tauri::AppHandle,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || jdeck_core::terminal::cmd_autorun::remove(&store)).await?;
    let status = jdeck_core::terminal::status(&app.state::<ConfigStore>())
        .map_err(|error| error.to_string())?;
    Ok(status)
}

#[tauri::command]
pub async fn install_powershell_profile(
    app: tauri::AppHandle,
    replace_other: Option<bool>,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|error| error.to_string())?;
    let outcome = blocking(move || {
        jdeck_core::terminal::powershell_profile::install(
            &store,
            &source,
            replace_other.unwrap_or(false),
        )
    })
    .await?;
    for warning in outcome.warnings {
        let _ = app.emit("operation-error", warning);
    }
    jdeck_core::terminal::status(&app.state::<ConfigStore>()).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn remove_powershell_profile(
    app: tauri::AppHandle,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || jdeck_core::terminal::powershell_profile::remove(&store)).await?;
    jdeck_core::terminal::status(&app.state::<ConfigStore>()).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn open_java_terminal(app: tauri::AppHandle) -> Result<(), String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|error| error.to_string())?;
    blocking(move || {
        jdeck_core::shims::deploy(&store, &source)?;
        jdeck_core::terminal::open(&store)
    })
    .await
}

#[tauri::command]
pub async fn scan_jdks(
    app: tauri::AppHandle,
    store: tauri::State<'_, ConfigStore>,
) -> Result<ScanReport, String> {
    let store = store.inner().clone();
    let report = blocking(move || scan::scan_and_merge(&store)).await?;
    notify(
        &app,
        &app.state::<ConfigStore>()
            .load()
            .map_err(|e| e.to_string())?,
    );
    Ok(report)
}

#[tauri::command]
pub async fn import_jdk(
    path: String,
    app: tauri::AppHandle,
    store: tauri::State<'_, ConfigStore>,
) -> Result<Config, String> {
    let store = store.inner().clone();
    let config = blocking(move || scan::import(&store, std::path::Path::new(&path))).await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn activate_jdk(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    tauri::async_runtime::spawn_blocking(move || activate(&app, &id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn save_settings(
    app: tauri::AppHandle,
    settings: jdeck_core::management::Settings,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let profile = profile_home(&app)?;
    let config = blocking(move || {
        jdeck_core::management::save_settings(&store, &settings, &executable, &profile)
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn setup_environment(app: tauri::AppHandle) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let source = shim_source(&app).map_err(|e| e.to_string())?;
    let profile = profile_home(&app)?;
    let config = blocking(move || {
        jdeck_core::shims::deploy(&store, &source)?;
        let receipt = jdeck_core::shims::install_environment(&store, &profile)?;
        store.update(|config| {
            if let Some(path) = receipt.backup_path {
                config.last_environment_backup = Some(path);
            }
            Ok(())
        })
    })
    .await?;
    notify(&app, &config);
    Ok(config)
}

#[tauri::command]
pub async fn remove_jdk(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let result = blocking(move || jdeck_core::management::remove_jdk(&store, &id)).await?;
    for warning in result.warnings {
        let _ = app.emit("operation-error", warning);
    }
    notify(&app, &result.config);
    Ok(result.config)
}

#[tauri::command]
pub async fn choose_directory() -> Result<Option<String>, String> {
    blocking(|| {
        jdeck_core::desktop::choose_directory()
            .map(|path| path.map(|path| path.to_string_lossy().into_owned()))
    })
    .await
}

#[tauri::command]
pub async fn open_jdk_directory(app: tauri::AppHandle, id: String) -> Result<(), String> {
    let config = app
        .state::<ConfigStore>()
        .load()
        .map_err(|e| e.to_string())?;
    let path = config
        .jdks
        .into_iter()
        .find(|jdk| jdk.id == id)
        .ok_or("Unknown JDK")?
        .path;
    blocking(move || {
        if !path.is_dir() {
            return Err(jdeck_core::Error::Invalid(
                "JDK directory is missing".into(),
            ));
        }
        jdeck_core::desktop::open_directory(&path)
    })
    .await
}

#[tauri::command]
pub async fn verify_java(app: tauri::AppHandle) -> Result<String, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || {
        use std::io::{Read, Seek};
        let config = store.load()?;
        let id = config
            .global_jdk_id
            .ok_or_else(|| jdeck_core::Error::Invalid("Select a JDK first".into()))?;
        let mut capture = tempfile::tempfile()?;
        let mut child = jdeck_core::platform::java_command(
            &store
                .home()
                .join("shims")
                .join(format!("java{}", std::env::consts::EXE_SUFFIX)),
        )
        .arg("-version")
        .env("JDECK_JAVA_VERSION", id)
        .env("JDECK_HOME", store.home())
        .stdin(std::process::Stdio::null())
        .stdout(capture.try_clone()?)
        .stderr(capture.try_clone()?)
        .spawn()?;
        let start = std::time::Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                capture.rewind()?;
                let mut text = String::new();
                capture.take(65536).read_to_string(&mut text)?;
                if !status.success() {
                    return Err(jdeck_core::Error::Invalid(text));
                }
                return Ok(text);
            }
            if start.elapsed().as_secs() >= 8 {
                child.kill()?;
                child.wait()?;
                return Err(jdeck_core::Error::Invalid(
                    "Java verification timed out".into(),
                ));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    })
    .await
}

#[tauri::command]
pub fn quit_app(app: tauri::AppHandle) {
    crate::jobs::request_exit(&app);
}

#[tauri::command]
pub async fn search_packages(
    app: tauri::AppHandle,
    query: jdeck_core::download::CatalogQuery,
) -> Result<Vec<jdeck_core::download::Package>, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let request = crate::jobs::RequestGuard::new(&app)?;
    let cancel = request.cancel.clone();
    blocking(move || {
        let _request = request;
        jdeck_core::download::catalog(&store, &query, &cancel)
    })
    .await
}
#[tauri::command]
pub async fn list_jvm_processes(
    store: tauri::State<'_, ConfigStore>,
) -> Result<Vec<JvmProcess>, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::jvm::list_jvm_processes(&store)).await
}

#[tauri::command]
pub async fn terminate_jvm_process(pid: u32, force: Option<bool>) -> Result<(), String> {
    blocking(move || jdeck_core::jvm::terminate_jvm_process(pid, force.unwrap_or(false))).await
}

#[tauri::command]
pub async fn capture_thread_dump(
    store: tauri::State<'_, ConfigStore>,
    pid: u32,
) -> Result<String, String> {
    let store = store.inner().clone();
    blocking(move || jdeck_core::jvm::capture_thread_dump(&store, pid)).await
}

#[tauri::command]
pub async fn save_thread_dump(
    app: tauri::AppHandle,
    pid: u32,
    contents: String,
) -> Result<String, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || {
        jdeck_core::jvm::save_thread_dump(&store, pid, &contents)
            .map(|path| path.to_string_lossy().into_owned())
    })
    .await
}

#[tauri::command]
pub async fn export_snapshot(app: tauri::AppHandle) -> Result<Snapshot, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::snapshot::export_snapshot(&store, &profile)).await
}

#[tauri::command]
pub async fn preview_snapshot(
    app: tauri::AppHandle,
    json: String,
) -> Result<SnapshotPreview, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || {
        let snapshot = jdeck_core::snapshot::parse_snapshot(json.as_bytes())?;
        jdeck_core::snapshot::preview_snapshot(&store, &profile, &snapshot)
    })
    .await
}

#[tauri::command]
pub async fn apply_snapshot(
    app: tauri::AppHandle,
    json: String,
    options: ApplyOptions,
) -> Result<ApplyResult, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    let result: ApplyResult = blocking(move || {
        let snapshot = jdeck_core::snapshot::parse_snapshot(json.as_bytes())?;
        jdeck_core::snapshot::apply_snapshot(&store, &profile, &snapshot, &options)
    })
    .await?;
    notify(&app, &result.config);
    Ok(result)
}

#[tauri::command]
pub async fn doctor_report(app: tauri::AppHandle) -> Result<jdeck_core::doctor::Report, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::doctor::diagnose(&store, &profile)).await
}
#[tauri::command]
pub async fn doctor_fix(app: tauri::AppHandle, id: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    let source = shim_source(&app).map_err(|e| e.to_string())?;
    let config = blocking(move || jdeck_core::doctor::fix(&store, &profile, &source, &id)).await?;
    notify(&app, &config);
    Ok(config)
}
#[tauri::command]
pub async fn restore_environment(app: tauri::AppHandle, backup: String) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config =
        blocking(move || jdeck_core::doctor::restore(&store, std::path::Path::new(&backup)))
            .await?;
    notify(&app, &config);
    Ok(config)
}
