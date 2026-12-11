use crate::{Error, Result};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

pub fn curl_executable() -> PathBuf {
    PathBuf::from("/usr/bin/curl")
}
pub fn tar_executable() -> PathBuf {
    PathBuf::from("/usr/bin/tar")
}

pub fn choose_directory() -> Result<Option<PathBuf>> {
    let output = Command::new("osascript")
        .args([
            "-e",
            "POSIX path of (choose folder with prompt \"Select a JDK or storage directory\")",
        ])
        .output()?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        if error.contains("-128") {
            return Ok(None);
        }
        return Err(Error::Invalid(error.into_owned()));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| Error::Invalid(e.to_string()))?;
    Ok(Some(PathBuf::from(text.trim())))
}

pub fn open_directory(path: &Path) -> Result<()> {
    Command::new("open").arg(path).spawn()?;
    Ok(())
}

pub fn open_url(address: &Path) -> Result<()> {
    Command::new("open").arg(address).spawn()?;
    Ok(())
}

pub fn set_autostart(enabled: bool, executable: &Path) -> Result<()> {
    let home =
        dirs::home_dir().ok_or_else(|| Error::Invalid("Cannot locate home directory".into()))?;
    let directory = home.join("Library/LaunchAgents");
    let path = directory.join("io.jdeck.desktop.plist");
    if path.exists() && !fs::read_to_string(&path)?.contains("<!-- Managed by JDeck -->") {
        return Err(Error::Invalid(
            "Existing launch agent is not owned by JDeck".into(),
        ));
    }
    if enabled {
        fs::create_dir_all(directory)?;
        let executable = executable
            .to_string_lossy()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;");
        let text = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\"><plist version=\"1.0\"><!-- Managed by JDeck --><dict><key>Label</key><string>io.jdeck.desktop</string><key>ProgramArguments</key><array><string>{executable}</string><string>--background</string></array><key>RunAtLoad</key><true/></dict></plist>");
        use std::io::Write;
        let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| Error::Io(e.error))?;
    } else if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}
