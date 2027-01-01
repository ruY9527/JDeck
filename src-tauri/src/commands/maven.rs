use super::{blocking, notify, profile_home, shim_source};
use jdeck_core::{
    config::ConfigStore,
    maven::{
        MavenBackup, MavenCatalogEntry, MavenInstall, MavenProgress, MavenStaleReport, MavenStatus,
        MirrorPreset,
    },
    model::Config,
};
use tauri::{Emitter, Manager};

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
pub async fn update_maven_meta(
    app: tauri::AppHandle,
    id: String,
    alias: Option<String>,
    note: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::maven::update_maven_meta(&store, &id, alias.as_deref(), note.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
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
pub async fn scan_maven_stale_files(app: tauri::AppHandle) -> Result<MavenStaleReport, String> {
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::scan_maven_stale_files(&profile)).await
}

#[tauri::command]
pub async fn clean_maven_stale_files(app: tauri::AppHandle) -> Result<MavenStaleReport, String> {
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::maven::clean_maven_stale_files(&profile)).await
}
