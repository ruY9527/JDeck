use super::{blocking, notify, profile_home, shim_source};
use jdeck_core::{
    config::ConfigStore,
    gradle::{GradleCacheDir, GradleCatalogEntry, GradleInstall, GradleProgress, GradleStatus},
    maven::MirrorPreset,
    model::Config,
};
use tauri::{Emitter, Manager};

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
pub async fn update_gradle_meta(
    app: tauri::AppHandle,
    id: String,
    alias: Option<String>,
    note: Option<String>,
) -> Result<Config, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let config = blocking(move || {
        jdeck_core::gradle::update_gradle_meta(&store, &id, alias.as_deref(), note.as_deref())
    })
    .await?;
    notify(&app, &config);
    Ok(config)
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
