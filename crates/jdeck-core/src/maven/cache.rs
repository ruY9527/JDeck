use super::{inspect_maven, io};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenStaleReport {
    pub repository: PathBuf,
    pub file_count: u64,
    pub total_bytes: u64,
    pub sample_paths: Vec<String>,
}

pub(super) fn is_stale_maven_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    name.ends_with(".lastUpdated") || name == "_remote.repositories"
}

pub(super) fn collect_stale_maven_files(root: &Path) -> Result<(Vec<(PathBuf, u64)>, u64)> {
    if !root.is_dir() {
        return Ok((Vec::new(), 0));
    }
    let mut found = Vec::new();
    let mut total_bytes = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in
            fs::read_dir(&directory).map_err(|e| io("read Maven repository", &directory, e))?
        {
            let entry = entry.map_err(|e| io("read Maven repository entry", &directory, e))?;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() && is_stale_maven_file(&path) {
                let len = meta.len();
                total_bytes = total_bytes.saturating_add(len);
                found.push((path, len));
            }
        }
    }
    Ok((found, total_bytes))
}

pub fn scan_maven_stale_files(profile_home: &Path) -> Result<MavenStaleReport> {
    let status = inspect_maven(profile_home)?;
    let (files, total_bytes) = collect_stale_maven_files(&status.local_repository)?;
    let sample_paths = files
        .iter()
        .take(20)
        .map(|(path, _)| {
            path.strip_prefix(&status.local_repository)
                .unwrap_or(path)
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    Ok(MavenStaleReport {
        repository: status.local_repository,
        file_count: files.len() as u64,
        total_bytes,
        sample_paths,
    })
}

pub fn clean_maven_stale_files(profile_home: &Path) -> Result<MavenStaleReport> {
    let status = inspect_maven(profile_home)?;
    let (files, total_bytes) = collect_stale_maven_files(&status.local_repository)?;
    let mut removed = 0u64;
    for (path, _) in &files {
        if fs::remove_file(path).is_ok() {
            removed += 1;
        }
    }
    Ok(MavenStaleReport {
        repository: status.local_repository,
        file_count: removed,
        total_bytes,
        sample_paths: Vec::new(),
    })
}
