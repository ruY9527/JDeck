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

/// Open an HTTPS link with the default browser.
///
/// The URL is passed as a single argv entry to `explorer.exe`, so characters
/// such as `&` or `%` inside a query string are never interpreted by a shell.
pub fn open_url(address: &Path) -> Result<()> {
    Command::new("explorer.exe").arg(address).spawn()?;
    Ok(())
}

pub fn focus_existing_jdeck_window() -> bool {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowW, GetWindowTextW, GetWindowThreadProcessId, SetForegroundWindow,
        ShowWindow, SW_RESTORE,
    };

    fn activate(hwnd: HWND) -> bool {
        if hwnd.is_null() {
            return false;
        }
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
        true
    }

    fn belongs_to_current_process(hwnd: HWND) -> bool {
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
        process == std::process::id()
    }

    let title = "JDeck\0".encode_utf16().collect::<Vec<_>>();
    let direct = unsafe { FindWindowW(null(), title.as_ptr()) };
    if !direct.is_null() && !belongs_to_current_process(direct) {
        return activate(direct);
    }

    struct Search {
        process: u32,
        title: *const u16,
        found: HWND,
    }
    unsafe extern "system" fn visit(hwnd: HWND, parameter: LPARAM) -> i32 {
        let search = &mut *(parameter as *mut Search);
        let mut process = 0;
        GetWindowThreadProcessId(hwnd, &mut process);
        if process == search.process {
            return 1;
        }
        let mut text = [0u16; 256];
        let length = GetWindowTextW(hwnd, text.as_mut_ptr(), text.len() as i32);
        if length > 0 {
            let actual = String::from_utf16_lossy(&text[..length as usize]);
            let expected = {
                let mut length = 0;
                while *search.title.add(length) != 0 {
                    length += 1;
                }
                String::from_utf16_lossy(std::slice::from_raw_parts(search.title, length))
            };
            if actual == expected {
                search.found = hwnd;
                return 0;
            }
        }
        1
    }

    let mut search = Search {
        process: std::process::id(),
        title: title.as_ptr(),
        found: null_mut(),
    };
    unsafe {
        EnumWindows(Some(visit), &mut search as *mut Search as LPARAM);
    }
    activate(search.found)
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
