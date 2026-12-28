use jdeck_core::{
    config::ConfigStore,
    download::{self, DownloadUpdate},
};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{Emitter, Manager};

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub job_id: String,
    pub package_id: String,
    pub sequence: u64,
    #[serde(flatten)]
    pub update: DownloadUpdate,
    pub error: Option<String>,
}
struct Job {
    cancel: Arc<AtomicBool>,
    progress: Progress,
}
#[derive(Default)]
struct Registry {
    running: HashMap<String, Job>,
    finished: VecDeque<Progress>,
}
impl Registry {
    fn start(&mut self, progress: Progress, cancel: Arc<AtomicBool>) -> Result<(), String> {
        if self.running.len() >= 2 {
            return Err("最多同时下载两个 JDK，请等待当前任务结束".into());
        }
        if self
            .running
            .values()
            .any(|job| job.progress.package_id == progress.package_id)
        {
            return Err("该 JDK 正在下载".into());
        }
        self.running
            .insert(progress.job_id.clone(), Job { cancel, progress });
        Ok(())
    }
    fn update(
        &mut self,
        id: &str,
        update: DownloadUpdate,
        error: Option<String>,
    ) -> Option<Progress> {
        let job = self.running.get_mut(id)?;
        job.progress.sequence += 1;
        job.progress.update = update;
        job.progress.error = error;
        let progress = job.progress.clone();
        if matches!(
            progress.update.stage.as_str(),
            "completed" | "failed" | "cancelled"
        ) {
            self.running.remove(id);
            self.finished.push_back(progress.clone());
            while self.finished.len() > 50 {
                self.finished.pop_front();
            }
        }
        Some(progress)
    }
    fn snapshot(&self) -> Vec<Progress> {
        self.finished
            .iter()
            .cloned()
            .chain(self.running.values().map(|job| job.progress.clone()))
            .collect()
    }
}
#[derive(Default)]
struct CatalogRequests {
    current: Option<Arc<AtomicBool>>,
}
impl CatalogRequests {
    fn replace(&mut self) -> Arc<AtomicBool> {
        self.cancel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.current = Some(cancel.clone());
        cancel
    }
    fn cancel(&self) {
        if let Some(cancel) = &self.current {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}
/// One cancellable native request (currently the update check).
#[derive(Default)]
struct SingleRequest {
    current: Option<Arc<AtomicBool>>,
}
impl SingleRequest {
    fn replace(&mut self) -> Arc<AtomicBool> {
        self.cancel();
        let cancel = Arc::new(AtomicBool::new(false));
        self.current = Some(cancel.clone());
        cancel
    }
    fn cancel(&self) {
        if let Some(cancel) = &self.current {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}
#[derive(Default)]
pub struct Runtime {
    jobs: Mutex<Registry>,
    sequence: AtomicU64,
    exiting: AtomicBool,
    catalog: Mutex<CatalogRequests>,
    requests: AtomicU64,
    update: Mutex<SingleRequest>,
    updates_running: AtomicU64,
    maven_install: Mutex<SingleRequest>,
    maven_installs_running: AtomicU64,
    gradle_install: Mutex<SingleRequest>,
    gradle_installs_running: AtomicU64,
}
impl Runtime {
    pub fn active(&self) -> bool {
        self.requests.load(Ordering::Relaxed) > 0
            || self.updates_running.load(Ordering::Relaxed) > 0
            || self.maven_installs_running.load(Ordering::Relaxed) > 0
            || self.gradle_installs_running.load(Ordering::Relaxed) > 0
            || self
                .jobs
                .lock()
                .map(|jobs| !jobs.running.is_empty())
                .unwrap_or(true)
    }

    /// Handle of the running update check, so the UI can cancel it.
    pub fn update_check_handle(&self) -> Option<Arc<AtomicBool>> {
        self.update
            .lock()
            .ok()
            .and_then(|guard| guard.current.clone())
    }

    /// Register a cancellable update check, superseding any previous one.
    pub fn begin_update_check(&self) -> Result<Arc<AtomicBool>, String> {
        if self.exiting.load(Ordering::Relaxed) {
            return Err("JDeck is closing".into());
        }
        let cancel = self
            .update
            .lock()
            .map_err(|error| error.to_string())?
            .replace();
        self.updates_running.fetch_add(1, Ordering::Relaxed);
        Ok(cancel)
    }

    /// Handle of the running Maven installation, so the UI can cancel it.
    pub fn maven_install_handle(&self) -> Option<Arc<AtomicBool>> {
        self.maven_install
            .lock()
            .ok()
            .and_then(|guard| guard.current.clone())
    }

    pub fn begin_maven_install(&self) -> Result<Arc<AtomicBool>, String> {
        if self.exiting.load(Ordering::Relaxed) {
            return Err("JDeck is closing".into());
        }
        let cancel = self
            .maven_install
            .lock()
            .map_err(|error| error.to_string())?
            .replace();
        self.maven_installs_running.fetch_add(1, Ordering::Relaxed);
        Ok(cancel)
    }

    pub fn gradle_install_handle(&self) -> Option<Arc<AtomicBool>> {
        self.gradle_install
            .lock()
            .ok()
            .and_then(|guard| guard.current.clone())
    }

    pub fn begin_gradle_install(&self) -> Result<Arc<AtomicBool>, String> {
        if self.exiting.load(Ordering::Relaxed) {
            return Err("JDeck is closing".into());
        }
        let cancel = self
            .gradle_install
            .lock()
            .map_err(|error| error.to_string())?
            .replace();
        self.gradle_installs_running.fetch_add(1, Ordering::Relaxed);
        Ok(cancel)
    }
}

/// Decrements the running counter when a Gradle installation fails or is cancelled.
pub struct GradleInstallGuard {
    app: tauri::AppHandle,
}
impl GradleInstallGuard {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}
impl Drop for GradleInstallGuard {
    fn drop(&mut self) {
        self.app
            .state::<Runtime>()
            .gradle_installs_running
            .fetch_sub(1, Ordering::Relaxed);
    }
}

/// Decrements the running counter when a Maven installation fails or is cancelled.
pub struct MavenInstallGuard {
    app: tauri::AppHandle,
}
impl MavenInstallGuard {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}
impl Drop for MavenInstallGuard {
    fn drop(&mut self) {
        self.app
            .state::<Runtime>()
            .maven_installs_running
            .fetch_sub(1, Ordering::Relaxed);
    }
}

/// Decrements the running counter even when the transport call fails or panics.
pub struct UpdateGuard {
    app: tauri::AppHandle,
}
impl UpdateGuard {
    pub fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}
impl Drop for UpdateGuard {
    fn drop(&mut self) {
        self.app
            .state::<Runtime>()
            .updates_running
            .fetch_sub(1, Ordering::Relaxed);
    }
}
pub struct RequestGuard {
    app: tauri::AppHandle,
    pub cancel: Arc<AtomicBool>,
}
impl RequestGuard {
    pub fn new(app: &tauri::AppHandle) -> Result<Self, String> {
        let runtime = app.state::<Runtime>();
        let _guard = runtime.jobs.lock().map_err(|e| e.to_string())?;
        if runtime.exiting.load(Ordering::Relaxed) {
            return Err("JDeck is closing".into());
        }
        let mut catalog = runtime.catalog.lock().map_err(|error| error.to_string())?;
        catalog.cancel();
        if runtime.requests.load(Ordering::Relaxed) >= 4 {
            return Err("查询过于频繁，请稍后重试".into());
        }
        runtime.requests.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            app: app.clone(),
            cancel: catalog.replace(),
        })
    }
}
impl Drop for RequestGuard {
    fn drop(&mut self) {
        self.app
            .state::<Runtime>()
            .requests
            .fetch_sub(1, Ordering::Relaxed);
    }
}
#[tauri::command]
pub fn download_jobs(runtime: tauri::State<'_, Runtime>) -> Result<Vec<Progress>, String> {
    Ok(runtime.jobs.lock().map_err(|e| e.to_string())?.snapshot())
}
#[tauri::command]
pub fn start_download(app: tauri::AppHandle, package_id: String) -> Result<Progress, String> {
    let runtime = app.state::<Runtime>();
    if runtime.exiting.load(Ordering::Relaxed) {
        return Err("JDeck is closing".into());
    }
    let mut jobs = runtime.jobs.lock().map_err(|e| e.to_string())?;
    if runtime.exiting.load(Ordering::Relaxed) {
        return Err("JDeck is closing".into());
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();
    let id = format!(
        "{}-{stamp}-{}",
        std::process::id(),
        runtime.sequence.fetch_add(1, Ordering::Relaxed)
    );
    let progress = Progress {
        job_id: id.clone(),
        package_id: package_id.clone(),
        sequence: 0,
        update: DownloadUpdate::stage("metadata"),
        error: None,
    };
    let cancel = Arc::new(AtomicBool::new(false));
    jobs.start(progress.clone(), cancel.clone())?;
    drop(jobs);
    let initial = progress.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<ConfigStore>();
        let emit = |update: DownloadUpdate, error: Option<String>| {
            let progress = app
                .state::<Runtime>()
                .jobs
                .lock()
                .ok()
                .and_then(|mut jobs| jobs.update(&id, update, error));
            if let Some(progress) = progress {
                let _ = app.emit("download-progress", &progress);
            }
        };
        let result = download::install(&store, &package_id, &cancel, |update| emit(update, None));
        match result {
            Ok(_) => {
                if let Ok(config) = store.load() {
                    crate::commands::notify(&app, &config);
                }
                emit(DownloadUpdate::stage("completed"), None);
            }
            Err(jdeck_core::Error::Cancelled) => emit(DownloadUpdate::stage("cancelled"), None),
            Err(error) => emit(DownloadUpdate::stage("failed"), Some(error.to_string())),
        }
    });
    Ok(initial)
}
#[tauri::command]
pub fn cancel_download(runtime: tauri::State<'_, Runtime>, job_id: String) -> Result<(), String> {
    if let Some(job) = runtime
        .jobs
        .lock()
        .map_err(|e| e.to_string())?
        .running
        .get(&job_id)
    {
        job.cancel.store(true, Ordering::Relaxed);
    }
    Ok(())
}
pub fn request_exit(app: &tauri::AppHandle) {
    let runtime = app.state::<Runtime>();
    if runtime.exiting.swap(true, Ordering::Relaxed) {
        return;
    }
    if let Ok(jobs) = runtime.jobs.lock() {
        if let Ok(catalog) = runtime.catalog.lock() {
            catalog.cancel();
        }
        if let Ok(update) = runtime.update.lock() {
            update.cancel();
        }
        if let Ok(maven_install) = runtime.maven_install.lock() {
            maven_install.cancel();
        }
        if let Ok(gradle_install) = runtime.gradle_install.lock() {
            gradle_install.cancel();
        }
        for job in jobs.running.values() {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Do not abandon a writer halfway through installation or orphan curl/tar.
        while app.state::<Runtime>().active() {
            std::thread::sleep(Duration::from_millis(50));
        }
        app.exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacing_catalog_cancels_only_the_superseded_request() {
        let mut requests = CatalogRequests::default();
        let first = requests.replace();
        assert!(!first.load(Ordering::Relaxed));
        let second = requests.replace();
        assert!(first.load(Ordering::Relaxed));
        assert!(!second.load(Ordering::Relaxed));
        requests.cancel();
        assert!(second.load(Ordering::Relaxed));
    }
    fn progress(id: &str, package: &str) -> Progress {
        Progress {
            job_id: id.into(),
            package_id: package.into(),
            sequence: 0,
            update: DownloadUpdate::stage("metadata"),
            error: None,
        }
    }
    fn start(registry: &mut Registry, id: &str, package: &str) -> Result<(), String> {
        registry.start(progress(id, package), Arc::new(AtomicBool::new(false)))
    }
    #[test]
    fn snapshots_keep_terminal_results_and_allow_retry() {
        let mut jobs = Registry::default();
        start(&mut jobs, "first", "package").unwrap();
        let initial = jobs.snapshot().pop().unwrap();
        let downloading = jobs
            .update("first", DownloadUpdate::stage("downloading"), None)
            .unwrap();
        let failed = jobs
            .update(
                "first",
                DownloadUpdate::stage("failed"),
                Some("network".into()),
            )
            .unwrap();
        assert!(initial.sequence < downloading.sequence && downloading.sequence < failed.sequence);
        assert!(jobs.running.is_empty());
        assert_eq!(jobs.snapshot()[0].error.as_deref(), Some("network"));
        assert!(jobs
            .update("first", DownloadUpdate::stage("downloading"), None)
            .is_none());
        start(&mut jobs, "retry", "package").unwrap();
        assert_eq!(jobs.snapshot().len(), 2);
    }
    #[test]
    fn running_limits_ignore_finished_history() {
        let mut jobs = Registry::default();
        start(&mut jobs, "a", "a").unwrap();
        assert!(start(&mut jobs, "duplicate", "a").is_err());
        start(&mut jobs, "b", "b").unwrap();
        assert!(start(&mut jobs, "c", "c").is_err());
        jobs.update("a", DownloadUpdate::stage("cancelled"), None)
            .unwrap();
        start(&mut jobs, "c", "c").unwrap();
        assert_eq!(jobs.running.len(), 2);
    }
    #[test]
    fn history_is_bounded() {
        let mut jobs = Registry::default();
        for index in 0..60 {
            let id = index.to_string();
            start(&mut jobs, &id, "same-package").unwrap();
            jobs.update(&id, DownloadUpdate::stage("completed"), None)
                .unwrap();
        }
        assert_eq!(jobs.snapshot().len(), 50);
        assert_eq!(jobs.snapshot()[0].job_id, "10");
    }
}
