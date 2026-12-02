pub use super::shell::{desired, read, write};
use crate::Result;
use std::{fs, path::Path};

pub fn create_directory_link(target: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link)?;
    Ok(())
}

pub fn remove_directory_link(path: &Path) -> Result<()> {
    fs::read_link(path)?;
    fs::remove_file(path)?;
    Ok(())
}
