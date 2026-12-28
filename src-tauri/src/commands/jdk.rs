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
pub fn load_config(store: tauri::State<'_, ConfigStore>) -> Result<Config, String> {
    store.load().map_err(|e| e.to_string())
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
