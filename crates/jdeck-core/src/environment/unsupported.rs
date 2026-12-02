use super::EnvironmentState;
use crate::{Error, Result};
use std::path::Path;

pub fn read(_profile_home: &Path) -> Result<EnvironmentState> {
    Err(Error::Invalid(
        "System environment integration supports Windows and macOS".into(),
    ))
}
pub fn desired(_before: &EnvironmentState, _home: &Path, _sync: bool) -> Result<EnvironmentState> {
    Err(Error::Invalid(
        "System environment integration supports Windows and macOS".into(),
    ))
}
pub fn write(_state: &EnvironmentState) -> Result<()> {
    Err(Error::Invalid(
        "System environment integration supports Windows and macOS".into(),
    ))
}
pub fn create_directory_link(target: &Path, link: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)?;
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (target, link);
        Err(Error::Invalid(
            "Directory links are unsupported on this OS".into(),
        ))
    }
}
pub fn remove_directory_link(path: &Path) -> Result<()> {
    std::fs::read_link(path)?;
    std::fs::remove_file(path)?;
    Ok(())
}
