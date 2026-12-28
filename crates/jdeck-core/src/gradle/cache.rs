use super::install::{real_child_of, safe_remove_tree};
use super::{directory_size, io};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GradleCacheDir {
    pub name: String,
    pub path: PathBuf,
    pub size_bytes: u64,
}

pub fn list_gradle_cache_dirs(home: &Path) -> Result<Vec<GradleCacheDir>> {
    let caches = home.join("caches");
    if !caches.is_dir() {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for entry in fs::read_dir(&caches).map_err(|e| io("read Gradle caches", &caches, e))? {
        let entry = entry.map_err(|e| io("read Gradle cache entry", &caches, e))?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let size_bytes = directory_size(&path).unwrap_or(0);
        result.push(GradleCacheDir {
            name,
            path,
            size_bytes,
        });
    }
    result.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes).then(a.name.cmp(&b.name)));
    Ok(result)
}

pub fn clean_gradle_cache_dir(home: &Path, name: &str) -> Result<u64> {
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\', ':', '\0']) {
        return Err(Error::Invalid("Invalid Gradle cache directory name".into()));
    }
    let caches = home.join("caches");
    if !caches.is_dir() {
        return Ok(0);
    }
    let target = caches.join(name);
    if !target.exists() {
        return Ok(0);
    }
    real_child_of(&target, &caches)?;
    let size = directory_size(&target).unwrap_or(0);
    safe_remove_tree(&target)?;
    Ok(size)
}
