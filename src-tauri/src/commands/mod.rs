mod gradle;
mod jdk;
mod maven;
mod projects;
mod system;
mod terminal;

pub use gradle::*;
pub use jdk::*;
pub use maven::*;
pub use projects::*;
pub use system::*;
pub use terminal::*;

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
