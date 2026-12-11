use std::path::PathBuf;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::{canonical_jdk_home, java_command, scan_roots};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{canonical_jdk_home, scan_roots};

#[cfg(not(target_os = "windows"))]
pub fn java_command(executable: &std::path::Path) -> std::process::Command {
    std::process::Command::new(executable)
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn canonical_jdk_home(home: &std::path::Path) -> std::io::Result<PathBuf> {
    home.canonicalize()
}

// Enables core unit tests on Linux runners without importing desktop OS APIs.
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn scan_roots() -> Vec<PathBuf> {
    let mut roots = vec![PathBuf::from("/usr/lib/jvm"), PathBuf::from("/opt/java")];
    if let Some(home) = dirs::home_dir() {
        roots.extend([home.join(".jdks"), home.join(".sdkman/candidates/java")]);
    }
    roots
}

/// Best-effort host UI locale ("zh-CN", "en-US", "en_US.UTF-8", ...).
///
/// `None` means "cannot detect"; callers then apply the documented fallback.
pub fn detect_system_locale() -> Option<String> {
    #[cfg(target_os = "windows")]
    if let Some(locale) = windows::system_locale() {
        let locale = locale.trim().to_string();
        if !locale.is_empty() {
            return Some(locale);
        }
    }
    for variable in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(value) = std::env::var(variable) {
            let value = value.trim();
            if !value.is_empty() && !value.starts_with("C") && value != "POSIX" {
                return Some(value.replace('_', "-").to_ascii_lowercase());
            }
        }
    }
    None
}

pub fn environment_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(java_home) = std::env::var_os("JAVA_HOME") {
        roots.push(java_home.into());
    }
    if let Some(path) = std::env::var_os("PATH") {
        for bin in std::env::split_paths(&path) {
            let java = bin.join(format!("java{}", std::env::consts::EXE_SUFFIX));
            if java.is_file() {
                // Canonicalize the executable, so links such as javapath resolve to the real JDK.
                if let Ok(actual) = java.canonicalize() {
                    if let Some(home) = actual.parent().and_then(|p| p.parent()) {
                        roots.push(home.into());
                    }
                }
            }
        }
    }
    roots
}
