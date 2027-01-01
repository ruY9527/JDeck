use super::{blocking, notify, profile_home, shim_source};
use jdeck_core::{
    config::ConfigStore,
    jvm::JvmProcess,
    mirror_probe::MirrorProbeResult,
    model::Config,
    snapshot::{ApplyOptions, ApplyResult, Snapshot, SnapshotPreview},
    updater::UpdateCheckResult,
};
use tauri::Manager;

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
pub async fn open_data_dir(app: tauri::AppHandle, subdir: Option<String>) -> Result<(), String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || {
        let target = match subdir.as_deref() {
            None | Some("") | Some("home") => store.home().to_path_buf(),
            Some("backups") => store.home().join("backups"),
            Some("dumps") => store.home().join("dumps"),
            Some(other) => {
                return Err(jdeck_core::Error::Invalid(format!(
                    "Unsupported data directory: {other}"
                )));
            }
        };
        std::fs::create_dir_all(&target)?;
        jdeck_core::desktop::open_directory(&target)
    })
    .await
}

#[tauri::command]
pub async fn list_backups(
    app: tauri::AppHandle,
) -> Result<jdeck_core::backups::BackupSummary, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || jdeck_core::backups::list_backups(&store)).await
}

#[tauri::command]
pub async fn prune_backups(app: tauri::AppHandle, keep: usize) -> Result<(usize, u64), String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || jdeck_core::backups::prune_backups(&store, keep, false)).await
}

#[tauri::command]
pub async fn preview_prune_backups(
    app: tauri::AppHandle,
    keep: usize,
) -> Result<(usize, u64), String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || jdeck_core::backups::prune_backups(&store, keep, true)).await
}

#[tauri::command]
pub async fn test_proxy(enabled: bool, url: String) -> Result<MirrorProbeResult, String> {
    let proxy = jdeck_core::model::ProxyConfig { enabled, url };
    blocking(move || Ok(jdeck_core::mirror_probe::test_proxy(&proxy))).await
}

#[tauri::command]
pub async fn bench_mirrors(app: tauri::AppHandle) -> Result<Vec<MirrorProbeResult>, String> {
    let store = app.state::<ConfigStore>().inner().clone();
    blocking(move || {
        let config = store.load()?;
        Ok(jdeck_core::mirror_probe::bench_mirrors(&config.proxy))
    })
    .await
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
