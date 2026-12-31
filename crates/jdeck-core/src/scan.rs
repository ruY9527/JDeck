use crate::{
    config::ConfigStore,
    model::{platform_path_key, Config, Jdk, JdkSource},
    platform, Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Stdio,
    time::{Duration, Instant},
};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub jdks: Vec<Jdk>,
    pub warnings: Vec<String>,
}

pub fn major_version(version: &str) -> Result<u32> {
    let value = version.trim().trim_matches('"');
    let value = value.strip_prefix("1.").unwrap_or(value);
    let digits: String = value.chars().take_while(char::is_ascii_digit).collect();
    digits
        .parse::<u32>()
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| Error::Invalid(format!("Unrecognized Java version: {version}")))
}

pub fn parse_release(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once('=')?;
            Some((
                key.trim().to_owned(),
                value.trim().trim_matches('"').to_owned(),
            ))
        })
        .collect()
}

fn normalized_arch(value: &str) -> String {
    match value.to_ascii_lowercase().as_str() {
        "amd64" | "x64" | "x86_64" => "x86_64".into(),
        "arm64" | "aarch64" => "aarch64".into(),
        "i386" | "i686" | "x86" => "x86".into(),
        other => other.into(),
    }
}

/// Accept a JDK root, macOS .jdk bundle, or Contents directory.
pub fn normalize_home(path: &Path) -> Result<PathBuf> {
    for home in [
        path.to_path_buf(),
        path.join("Contents/Home"),
        path.join("Home"),
    ] {
        if home
            .join(format!("bin/java{}", std::env::consts::EXE_SUFFIX))
            .is_file()
            && home
                .join(format!("bin/javac{}", std::env::consts::EXE_SUFFIX))
                .is_file()
        {
            return Ok(platform::canonical_jdk_home(&home)?);
        }
    }
    Err(Error::Invalid(format!(
        "{} is not a JDK (bin/java and bin/javac required)",
        path.display()
    )))
}

pub fn inspect(path: &Path, source: JdkSource) -> Result<Jdk> {
    let home = normalize_home(path)?;
    let mut properties = match fs::read_to_string(home.join("release")) {
        Ok(text) => parse_release(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => return Err(e.into()),
    };
    let has_version = properties
        .get("JAVA_RUNTIME_VERSION")
        .filter(|v| major_version(v).is_ok())
        .or_else(|| properties.get("JAVA_VERSION"))
        .is_some_and(|v| major_version(v).is_ok());
    if !has_version
        || !properties.contains_key("OS_ARCH")
        || !properties.contains_key("IMPLEMENTOR")
    {
        // A partial release file is common for older JDK 8 distributions.
        for (key, value) in probe_java(&home)? {
            properties.entry(key).or_insert(value);
        }
        if !has_version {
            if let Some(version) = properties.remove("PROBED_VERSION") {
                properties.insert("JAVA_VERSION".into(), version);
            }
        }
    }
    let version = properties
        .get("JAVA_RUNTIME_VERSION")
        .filter(|v| major_version(v).is_ok())
        .or_else(|| properties.get("JAVA_VERSION"))
        .ok_or_else(|| Error::Invalid("JDK did not report a version".into()))?
        .clone();
    let major_version = major_version(&version)?;
    // A complete release file alone does not guarantee a bootable modular JDK.
    // Incomplete installs can contain java/javac while the runtime image is missing.
    if major_version >= 9 && !home.join("lib/modules").is_file() {
        return Err(Error::Invalid(format!(
            "Incomplete JDK {version}: {} is missing; reinstall the complete JDK",
            home.join("lib/modules").display()
        )));
    }
    let vendor = properties
        .get("IMPLEMENTOR")
        .cloned()
        .unwrap_or_else(|| "Unknown".into());
    let arch = normalized_arch(
        properties
            .get("OS_ARCH")
            .map(String::as_str)
            .unwrap_or("unknown"),
    );
    let slug: String = vendor
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    // Stable FNV-1a path suffix distinguishes two installs of the same release.
    let hash = platform_path_key(&home)
        .bytes()
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
    let id = format!("{}-{version}-{arch}-{hash:016x}", slug.trim_matches('-'));
    Ok(Jdk {
        id,
        name: format!("{vendor} {version}"),
        version,
        major_version,
        vendor,
        arch,
        size_bytes: directory_size(&home),
        path: home,
        source,
        alias: None,
        note: None,
    })
}

fn probe_java(home: &Path) -> Result<BTreeMap<String, String>> {
    // File-backed output avoids deadlocks from a JVM filling piped stderr.
    let capture = tempfile::tempfile()?;
    let mut command =
        platform::java_command(&home.join(format!("bin/java{}", std::env::consts::EXE_SUFFIX)));
    command
        .args(["-XshowSettings:properties", "-version"])
        .env("JAVA_HOME", home)
        .stdin(Stdio::null())
        .stdout(capture.try_clone()?)
        .stderr(capture.try_clone()?);
    let mut child = command.spawn()?;
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(Error::Invalid(format!(
                    "java -version failed in {}: {status}",
                    home.display()
                )));
            }
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::Invalid(format!(
                "java -version timed out in {}",
                home.display()
            )));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    use std::io::{Seek, SeekFrom};
    let mut capture = capture;
    capture.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    capture.take(256 * 1024).read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes);
    parse_probe(&text)
}

fn parse_probe(text: &str) -> Result<BTreeMap<String, String>> {
    let mut result: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if let Some((key, value)) = line.trim().split_once(" = ") {
            let target = match key.trim() {
                "java.version" => Some("PROBED_VERSION"),
                "java.vendor" => Some("IMPLEMENTOR"),
                "os.arch" => Some("OS_ARCH"),
                _ => None,
            };
            if let Some(key) = target {
                result.insert(key.into(), value.trim().into());
            }
        }
    }
    if !result.contains_key("PROBED_VERSION") {
        for line in text.lines() {
            if line.contains("version") {
                if let Some(version) = line.split('"').nth(1).filter(|s| major_version(s).is_ok()) {
                    result.insert("PROBED_VERSION".into(), version.into());
                    break;
                }
            }
        }
    }
    if !result.contains_key("PROBED_VERSION") {
        return Err(Error::Invalid("Cannot parse java -version output".into()));
    }
    result.insert("JAVA_VERSION".into(), result["PROBED_VERSION"].clone());
    Ok(result)
}

fn directory_size(home: &Path) -> u64 {
    let mut size: u64 = 0;
    let mut visited = HashSet::new();
    let mut pending = vec![home.to_path_buf()];
    while let Some(path) = pending.pop() {
        let Ok(canonical) = path.canonicalize() else {
            continue;
        };
        if !visited.insert(platform_path_key(&canonical)) {
            continue;
        }
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                if let Ok(meta) = entry.path().symlink_metadata() {
                    if meta.is_symlink() {
                        continue;
                    }
                    if meta.is_dir() {
                        pending.push(entry.path());
                    } else {
                        size = size.saturating_add(meta.len());
                    }
                }
            }
        }
    }
    size
}

pub fn scan_paths(roots: &[PathBuf]) -> ScanReport {
    let mut report = ScanReport::default();
    let mut visited = HashSet::new();
    let mut homes = HashSet::new();
    let mut pending: Vec<_> = roots.iter().cloned().map(|p| (p, 0u8)).collect();
    while let Some((path, depth)) = pending.pop() {
        if !path.is_dir() {
            continue;
        }
        let canonical = match path.canonicalize() {
            Ok(p) => p,
            Err(e) => {
                report.warnings.push(format!("{}: {e}", path.display()));
                continue;
            }
        };
        if !visited.insert(platform_path_key(&canonical)) {
            continue;
        }
        if visited.len() > 20_000 {
            report.warnings.push(
                "Scan directory limit reached (20,000); import additional JDK paths manually"
                    .into(),
            );
            break;
        }
        if let Ok(home) = normalize_home(&path) {
            if homes.insert(platform_path_key(&home)) {
                match inspect(&home, JdkSource::Imported) {
                    Ok(jdk) => report.jdks.push(jdk),
                    Err(e) => report.warnings.push(format!("{}: {e}", path.display())),
                }
            }
            continue;
        }
        if depth >= 4 {
            continue;
        }
        match fs::read_dir(&path) {
            Ok(entries) => {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name == ".jdeck-staging" || name.starts_with(".jdeck-trash-") {
                        continue;
                    }
                    if entry.path().is_dir() {
                        pending.push((entry.path(), depth + 1));
                    }
                }
            }
            Err(e) => report.warnings.push(format!("{}: {e}", path.display())),
        }
    }
    report.jdks.sort_by(|a, b| {
        b.major_version
            .cmp(&a.major_version)
            .then(a.name.cmp(&b.name))
            .then(a.path.cmp(&b.path))
    });
    report
}

pub fn scan_system(config: &Config) -> ScanReport {
    let mut roots = platform::scan_roots();
    roots.extend(platform::environment_roots());
    roots.push(config.jdks_dir.clone());
    roots.extend(config.jdks.iter().map(|jdk| jdk.path.clone()));
    scan_paths(&roots)
}

fn merge_jdk(config: &mut Config, mut found: Jdk) {
    if let Some(existing) = config
        .jdks
        .iter_mut()
        .find(|jdk| platform_path_key(&jdk.path) == platform_path_key(&found.path))
    {
        found.id = existing.id.clone();
        found.source = existing.source.clone();
        *existing = found;
    } else {
        config.jdks.push(found);
    }
}

pub fn scan_and_merge(store: &ConfigStore) -> Result<ScanReport> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let report = scan_system(&config);
    store.update(|config| {
        for jdk in &report.jdks {
            merge_jdk(config, jdk.clone());
        }
        Ok(())
    })?;
    Ok(report)
}

pub fn import(store: &ConfigStore, path: &Path) -> Result<Config> {
    let _lock = crate::shims::operation_lock(store)?;
    let jdk = inspect(path, JdkSource::Imported)?;
    store.update(move |config| {
        merge_jdk(config, jdk);
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanner_excludes_download_staging_and_removal_quarantine() {
        let temp = tempfile::tempdir().unwrap();
        for name in [".jdeck-staging/partial", ".jdeck-trash-123"] {
            let home = temp.path().join(name);
            fs::create_dir_all(home.join("bin")).unwrap();
            fs::create_dir(home.join("lib")).unwrap();
            for command in ["java", "javac"] {
                fs::write(
                    home.join(format!("bin/{command}{}", std::env::consts::EXE_SUFFIX)),
                    b"fixture",
                )
                .unwrap();
            }
            fs::write(
                home.join("release"),
                "JAVA_VERSION=\"21\"\nIMPLEMENTOR=\"Test\"\nOS_ARCH=\"x86_64\"\n",
            )
            .unwrap();
            fs::write(home.join("lib/modules"), b"fixture").unwrap();
        }
        assert!(scan_paths(&[temp.path().to_path_buf()]).jdks.is_empty());
    }

    #[test]
    fn parses_legacy_and_modern_major_versions() {
        for (text, major) in [
            ("1.8.0_432-b06", 8),
            ("11.0.16.1", 11),
            ("21.0.5+11-LTS", 21),
            ("25-ea", 25),
        ] {
            assert_eq!(major_version(text).unwrap(), major);
        }
        for invalid in ["", "0", "java 21", "unknown"] {
            assert!(major_version(invalid).is_err());
        }
    }

    #[test]
    fn parses_probe_properties_and_standard_header() {
        let properties = parse_probe("    java.version = 17.0.13\n    java.vendor = Eclipse Adoptium\n    os.arch = aarch64\n").unwrap();
        assert_eq!(properties["IMPLEMENTOR"], "Eclipse Adoptium");
        assert_eq!(properties["JAVA_VERSION"], "17.0.13");
        assert_eq!(
            parse_probe("openjdk version \"1.8.0_432\"\n").unwrap()["JAVA_VERSION"],
            "1.8.0_432"
        );
        assert!(parse_probe("broken executable output").is_err());
    }
}
