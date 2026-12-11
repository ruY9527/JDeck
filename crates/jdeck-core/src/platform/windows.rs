use std::path::PathBuf;
use winreg::{
    enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
    RegKey,
};

pub fn canonical_jdk_home(home: &std::path::Path) -> std::io::Result<PathBuf> {
    let home = home.canonicalize()?;
    if let Some(text) = home.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        if let Some(unc) = text.strip_prefix("UNC\\") {
            return Ok(PathBuf::from(format!(r"\\{unc}")));
        }
        return Ok(PathBuf::from(text));
    }
    Ok(home)
}

pub fn java_command(executable: &std::path::Path) -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut command = std::process::Command::new(executable);
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    command
}

/// UI language configured in Windows settings (`HKCU\Control Panel\International`).
pub fn system_locale() -> Option<String> {
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\International", KEY_READ)
        .ok()?;
    key.get_value::<String, _>("LocaleName").ok()
}

pub fn scan_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for variable in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(base) = std::env::var_os(variable) {
            let base = PathBuf::from(base);
            for vendor in [
                "Java",
                "Eclipse Adoptium",
                "Microsoft",
                "Amazon Corretto",
                "Zulu",
                "BellSoft",
                "Semeru",
            ] {
                roots.push(base.join(vendor));
            }
        }
    }
    if let Some(home) = dirs::home_dir() {
        roots.extend([home.join(".jdks"), home.join("scoop/apps")]);
    }
    for hive in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        let hive = RegKey::predef(hive);
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            if let Ok(key) = hive.open_subkey_with_flags("SOFTWARE\\JavaSoft", KEY_READ | view) {
                registry_homes(&key, 0, &mut roots);
            }
        }
    }
    roots
}

fn registry_homes(key: &RegKey, depth: u8, roots: &mut Vec<PathBuf>) {
    if let Ok(home) = key.get_value::<String, _>("JavaHome") {
        roots.push(home.into());
    }
    if depth >= 4 {
        return;
    }
    for name in key.enum_keys().flatten() {
        if let Ok(child) = key.open_subkey(name) {
            registry_homes(&child, depth + 1, roots);
        }
    }
}
