use crate::{Error, Result};
use std::path::{Path, PathBuf};
pub fn curl_executable() -> PathBuf {
    PathBuf::from("/usr/bin/curl")
}
pub fn tar_executable() -> PathBuf {
    PathBuf::from("/usr/bin/tar")
}
pub fn choose_directory() -> Result<Option<PathBuf>> {
    Err(Error::Invalid(
        "Native directory picker supports Windows and macOS".into(),
    ))
}
pub fn open_directory(path: &Path) -> Result<()> {
    std::process::Command::new("xdg-open").arg(path).spawn()?;
    Ok(())
}
pub fn open_url(address: &Path) -> Result<()> {
    std::process::Command::new("xdg-open")
        .arg(address)
        .spawn()?;
    Ok(())
}
pub fn set_autostart(_enabled: bool, _executable: &Path) -> Result<()> {
    Err(Error::Invalid(
        "Login launch supports Windows and macOS".into(),
    ))
}
