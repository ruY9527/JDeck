use crate::{Error, Result};
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

pub fn curl_executable() -> PathBuf {
    system_tool("curl.exe")
}
pub fn tar_executable() -> PathBuf {
    system_tool("tar.exe")
}
fn system_tool(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
        .join("System32")
        .join(name)
}

pub fn choose_directory() -> Result<Option<PathBuf>> {
    let script = r#"[Console]::OutputEncoding = [Text.UTF8Encoding]::new(); Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Select a JDK or storage directory'; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { [Console]::WriteLine($d.SelectedPath) }; $d.Dispose()"#;
    let output = crate::platform::java_command(Path::new("powershell.exe"))
        .args(["-NoProfile", "-STA", "-Command", script])
        .output()?;
    if !output.status.success() {
        return Err(Error::Invalid(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    let text = String::from_utf8(output.stdout).map_err(|e| Error::Invalid(e.to_string()))?;
    let text = text.trim_start_matches('\u{feff}').trim();
    Ok((!text.is_empty()).then(|| PathBuf::from(text)))
}

pub fn open_directory(path: &Path) -> Result<()> {
    Command::new("explorer.exe").arg(path).spawn()?;
    Ok(())
}

pub fn set_autostart(enabled: bool, executable: &Path) -> Result<()> {
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    if enabled {
        let value = format!("\"{}\" --background", executable.display());
        key.set_value("JDeck", &value)?;
    } else {
        match key.delete_value("JDeck") {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}
