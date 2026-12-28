use super::{activate, blocking, notify, profile_home, shim_source};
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
pub async fn install_unix_profile(
    app: tauri::AppHandle,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    let source = shim_source(&app).map_err(|error| error.to_string())?;
    blocking(move || {
        if !cfg!(unix) {
            return Err(jdeck_core::Error::Invalid(
                "Unix shell profile integration is only available on macOS and Linux".into(),
            ));
        }
        jdeck_core::shims::deploy(&store, &source)?;
        let shims = store.home().join("shims");
        jdeck_core::terminal::unix_profile::install_at(&store, &profile, &shims)
    })
    .await?;
    jdeck_core::terminal::status(&app.state::<ConfigStore>()).map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn remove_unix_profile(
    app: tauri::AppHandle,
) -> Result<jdeck_core::terminal::TerminalStatus, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    let profile = profile_home(&app)?;
    blocking(move || jdeck_core::terminal::unix_profile::uninstall_at(&store, &profile)).await?;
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
