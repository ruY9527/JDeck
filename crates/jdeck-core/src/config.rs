use crate::{model::Config, Error, Result};
use fs2::FileExt;
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct ConfigStore {
    home: PathBuf,
}

impl ConfigStore {
    pub fn new(home: PathBuf) -> Self {
        Self { home }
    }

    pub fn user_default() -> Result<Self> {
        if let Some(home) = std::env::var_os("JDECK_HOME") {
            let home = PathBuf::from(home);
            if !home.is_absolute() {
                return Err(Error::Invalid("JDECK_HOME must be absolute".into()));
            }
            return Ok(Self::new(home));
        }
        let home =
            dirs::home_dir().ok_or_else(|| Error::Invalid("Cannot locate user home".into()))?;
        Ok(Self::new(home.join(".jdeck")))
    }

    pub fn home(&self) -> &Path {
        &self.home
    }
    pub fn path(&self) -> PathBuf {
        self.home.join("config.json")
    }

    pub fn initialize(&self) -> Result<Config> {
        self.update(|_| Ok(()))
    }

    pub fn load(&self) -> Result<Config> {
        let bytes = fs::read(self.path())?;
        Config::parse(&bytes, &self.home)
    }

    pub fn update(&self, operation: impl FnOnce(&mut Config) -> Result<()>) -> Result<Config> {
        fs::create_dir_all(&self.home)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(self.home.join("config.lock"))?;
        lock.lock_exclusive()?;
        let mut config = if self.path().exists() {
            self.load()?
        } else {
            Config::new(&self.home)
        };
        operation(&mut config)?;
        config.validate()?;
        config.revision = config.revision.saturating_add(1);
        let mut temp = tempfile::NamedTempFile::new_in(&self.home)?;
        temp.write_all(&serde_json::to_vec_pretty(&config)?)?;
        temp.write_all(b"\n")?;
        temp.as_file().sync_all()?;
        temp.persist(self.path()).map_err(|e| Error::Io(e.error))?;
        // On Unix, persist the directory entry as well as the file contents.
        #[cfg(unix)]
        fs::File::open(&self.home)?.sync_all()?;
        Ok(config)
    }
}
