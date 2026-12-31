#[cfg(feature = "manager")]
pub mod backups;
#[cfg(feature = "manager")]
pub mod config;
#[cfg(feature = "manager")]
pub mod desktop;
#[cfg(feature = "manager")]
pub mod doctor;
#[cfg(feature = "downloads")]
pub mod download;
#[cfg(feature = "manager")]
pub mod environment;
#[cfg(feature = "manager")]
pub mod gradle;
#[cfg(feature = "manager")]
pub mod jvm;
#[cfg(feature = "manager")]
pub mod management;
#[cfg(feature = "manager")]
pub mod maven;
#[cfg(feature = "downloads")]
pub mod mirror_probe;
pub mod model;
#[cfg(feature = "manager")]
pub mod platform;
#[cfg(feature = "manager")]
pub mod projects;
#[cfg(feature = "manager")]
pub mod scan;
pub mod selection;
#[cfg(feature = "manager")]
pub mod shims;
#[cfg(feature = "manager")]
pub mod snapshot;
#[cfg(feature = "manager")]
pub mod terminal;
#[cfg(feature = "downloads")]
pub mod transport;
#[cfg(feature = "downloads")]
pub mod updater;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Invalid(String),
    #[error("无法建立 current 固定路径（{operation}，{path}）：{source}。请从常规 PowerShell 或资源管理器启动 JDeck 后重试。")]
    DirectoryLink {
        operation: &'static str,
        path: std::path::PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Operation cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;
