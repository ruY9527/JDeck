#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod unsupported;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub use unsupported::*;

/// Exclusive per-profile lock preventing duplicate desktop instances and tray icons.
pub struct InstanceLock {
    _file: std::fs::File,
}

impl InstanceLock {
    pub fn try_acquire(store: &crate::config::ConfigStore) -> crate::Result<Option<Self>> {
        use fs2::FileExt;
        std::fs::create_dir_all(store.home())?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(store.home().join("app.lock"))?;
        match file.try_lock_exclusive() {
            Ok(()) => Ok(Some(Self { _file: file })),
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.raw_os_error() == fs2::lock_contended_error().raw_os_error() =>
            {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod instance_lock_tests {
    use super::*;
    use crate::config::ConfigStore;

    #[test]
    fn instance_lock_blocks_duplicate_same_profile_and_releases_on_drop() {
        let temp = tempfile::tempdir().unwrap();
        let store_a = ConfigStore::new(temp.path().join("profile-a"));
        let store_b = ConfigStore::new(temp.path().join("profile-b"));
        let first = InstanceLock::try_acquire(&store_a).unwrap();
        assert!(first.is_some());
        assert!(InstanceLock::try_acquire(&store_a).unwrap().is_none());
        assert!(InstanceLock::try_acquire(&store_b).unwrap().is_some());
        drop(first);
        assert!(InstanceLock::try_acquire(&store_a).unwrap().is_some());
    }
}
