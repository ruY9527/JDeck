use crate::{
    config::ConfigStore,
    management::InstallRecord,
    model::{Jdk, JdkSource},
    transport::{self, CurlClient},
    Error, Result,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read,
    path::{Component, Path},
    sync::atomic::AtomicBool,
    time::Duration,
};

const API: &str = "https://api.foojay.io/disco/v3.0";
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct CatalogQuery {
    pub version: Option<u32>,
    #[serde(default)]
    pub lts: bool,
    pub distribution: Option<String>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Package {
    pub id: String,
    pub distribution: String,
    pub java_version: String,
    pub major_version: u32,
    pub architecture: String,
    pub operating_system: String,
    pub archive_type: String,
    pub filename: String,
    #[serde(default, deserialize_with = "package_size")]
    pub size: u64,
    #[serde(default)]
    pub term_of_support: String,
    #[serde(default, deserialize_with = "production_use")]
    pub free_use_in_production: bool,
}
// Disco can use -1 or null for an unknown size and null for an unknown licence flag.
// Unknown metadata should not make the entire compatible package list unreadable.
fn package_size<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<u64, D::Error> {
    Ok(Option::<i64>::deserialize(deserializer)?
        .unwrap_or(0)
        .max(0) as u64)
}
fn production_use<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<bool, D::Error> {
    Ok(Option::<bool>::deserialize(deserializer)?.unwrap_or(false))
}
#[derive(Deserialize)]
struct Envelope<T> {
    result: Vec<T>,
}
#[derive(Deserialize)]
struct PackageInfo {
    filename: String,
    direct_download_uri: String,
    #[serde(default)]
    checksum: String,
    #[serde(default)]
    checksum_type: String,
    #[serde(default)]
    checksum_uri: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct DownloadUpdate {
    pub stage: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: f64,
}
impl DownloadUpdate {
    pub fn stage(stage: &str) -> Self {
        Self {
            stage: stage.into(),
            bytes: 0,
            total: None,
            speed: 0.0,
        }
    }
}
fn api_arch() -> &'static str {
    if std::env::consts::ARCH == "aarch64" {
        "aarch64"
    } else {
        "x64"
    }
}
fn native_arch(arch: &str) -> &str {
    match arch {
        "x64" | "amd64" => "x86_64",
        "arm64" => "aarch64",
        other => other,
    }
}

pub fn catalog(
    store: &ConfigStore,
    query: &CatalogQuery,
    cancel: &AtomicBool,
) -> Result<Vec<Package>> {
    let mut address =
        url::Url::parse(&format!("{API}/packages")).map_err(|e| Error::Invalid(e.to_string()))?;
    {
        let mut pairs = address.query_pairs_mut();
        pairs.extend_pairs([
            ("package_type", "jdk"),
            ("release_status", "ga"),
            ("latest", "available"),
            ("directly_downloadable", "true"),
            ("javafx_bundled", "false"),
            ("operating_system", std::env::consts::OS),
            ("architecture", api_arch()),
            (
                "archive_type",
                if cfg!(target_os = "windows") {
                    "zip"
                } else {
                    "tar.gz"
                },
            ),
        ]);
        if let Some(version) = query.version {
            if ![8, 11, 17, 21, 25].contains(&version) {
                return Err(Error::Invalid("Unsupported version filter".into()));
            }
            pairs.append_pair("version", &version.to_string());
        }
        if query.lts {
            pairs.append_pair("term_of_support", "lts");
        }
        if let Some(distro) = &query.distribution {
            if ![
                "temurin",
                "graalvm_community",
                "graalvm_ce17",
                "corretto",
                "zulu",
                "microsoft",
                "liberica",
            ]
            .contains(&distro.as_str())
            {
                return Err(Error::Invalid("Unknown distribution filter".into()));
            }
            pairs.append_pair("distro", distro);
        }
    }
    let bytes = CurlClient::new(store.load()?.proxy).get(address.as_str(), cancel)?;
    let mut packages: Vec<Package> = serde_json::from_slice::<Envelope<Package>>(&bytes)?
        .result
        .into_iter()
        .filter(|p| {
            p.operating_system == std::env::consts::OS
                && native_arch(&p.architecture) == std::env::consts::ARCH
                && ["zip", "tar.gz"].contains(&p.archive_type.as_str())
        })
        .collect();
    packages.truncate(500);
    Ok(packages)
}
fn validate_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 128
        || [".", ".."].contains(&id)
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    {
        return Err(Error::Invalid("Invalid package identifier".into()));
    }
    Ok(())
}
pub fn install(
    store: &ConfigStore,
    id: &str,
    cancel: &AtomicBool,
    mut progress: impl FnMut(DownloadUpdate),
) -> Result<Jdk> {
    validate_id(id)?;
    transport::check_cancel(cancel)?;
    progress(DownloadUpdate::stage("metadata"));
    let config = store.load()?;
    let client = CurlClient::new(config.proxy);
    let info = serde_json::from_slice::<Envelope<PackageInfo>>(
        &client.get(&format!("{API}/ids/{id}"), cancel)?,
    )?
    .result
    .into_iter()
    .next()
    .ok_or_else(|| Error::Invalid("Foojay package was not found".into()))?;
    if !info.filename.ends_with(".zip") && !info.filename.ends_with(".tar.gz") {
        return Err(Error::Invalid(
            "Only ZIP and tar.gz JDK archives are supported".into(),
        ));
    }
    let checksum = if info.checksum_type.eq_ignore_ascii_case("sha256")
        && is_sha256(info.checksum.trim())
    {
        info.checksum.trim().to_owned()
    } else if info.checksum_type.eq_ignore_ascii_case("sha256") && !info.checksum_uri.is_empty() {
        let text = String::from_utf8(client.get(&info.checksum_uri, cancel)?)
            .map_err(|e| Error::Invalid(e.to_string()))?;
        checksum_from_file(&text, &info.filename)
            .ok_or_else(|| Error::Invalid("Checksum file has no SHA-256 for this package".into()))?
    } else {
        return Err(Error::Invalid(
            "Publisher has not provided a SHA-256 checksum; installation stopped".into(),
        ));
    };
    fs::create_dir_all(&config.jdks_dir)?;
    let staging = config.jdks_dir.join(".jdeck-staging");
    fs::create_dir_all(&staging)?;
    if fs::read_link(&staging).is_ok()
        || staging.canonicalize()?.parent() != Some(config.jdks_dir.canonicalize()?.as_path())
    {
        return Err(Error::Invalid(
            "Download staging directory must be a real child of JDK storage".into(),
        ));
    }
    let archive = tempfile::NamedTempFile::new_in(&staging)?;
    client.download(
        &info.direct_download_uri,
        archive.path(),
        cancel,
        |bytes, total, speed| {
            progress(DownloadUpdate {
                stage: "downloading".into(),
                bytes,
                total,
                speed,
            })
        },
    )?;
    progress(DownloadUpdate::stage("verifying"));
    verify_sha256(archive.path(), &checksum, cancel)?;
    progress(DownloadUpdate::stage("extracting"));
    let unpacked = tempfile::tempdir_in(&staging)?;
    extract_archive(archive.path(), unpacked.path(), cancel)?;
    progress(DownloadUpdate::stage("installing"));
    commit_install(store, id, unpacked.path(), &config.jdks_dir, cancel)
}
fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}
fn checksum_from_file(text: &str, filename: &str) -> Option<String> {
    for line in text.lines() {
        let columns: Vec<_> = line.split_whitespace().collect();
        if let Some(hash) = columns.first().filter(|hash| is_sha256(hash)) {
            if columns.len() == 1
                || columns
                    .get(1)
                    .is_some_and(|name| name.trim_start_matches('*') == filename)
            {
                return Some((*hash).into());
            }
        }
        if let Some((prefix, hash)) = line.split_once(" = ") {
            if prefix == format!("SHA256 ({filename})") && is_sha256(hash.trim()) {
                return Some(hash.trim().into());
            }
        }
    }
    None
}
pub fn verify_sha256(path: &Path, expected: &str, cancel: &AtomicBool) -> Result<()> {
    if !is_sha256(expected) {
        return Err(Error::Invalid("Invalid SHA-256 digest".into()));
    }
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        transport::check_cancel(cancel)?;
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    let actual: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(Error::Invalid(format!(
            "SHA-256 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(())
}
fn safe_archive_path(value: &str) -> bool {
    !value.contains(['\\', ':', '\0'])
        && !value.starts_with('/')
        && !Path::new(value).components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}
pub(crate) fn extract_archive(archive: &Path, directory: &Path, cancel: &AtomicBool) -> Result<()> {
    let executable = crate::desktop::tar_executable();
    let bytes = transport::capture(
        crate::platform::java_command(&executable)
            .arg("-tf")
            .arg(archive),
        cancel,
        Duration::from_secs(60),
        16 * 1024 * 1024,
    )?;
    let listing = String::from_utf8(bytes).map_err(|e| Error::Invalid(e.to_string()))?;
    if listing.lines().count() > 100_000 || listing.lines().any(|name| !safe_archive_path(name)) {
        return Err(Error::Invalid(
            "Archive contains unsafe paths or too many entries".into(),
        ));
    }
    // libarchive's default extraction rejects traversal through symlinks and hardlinks.
    // Never pass -P/--absolute-paths or -U/--unlink here.
    transport::capture_checked(
        crate::platform::java_command(&executable)
            .args(["-xf"])
            .arg(archive)
            .arg("-C")
            .arg(directory)
            .args(["--safe-writes", "--no-same-owner", "--no-same-permissions"]),
        cancel,
        Duration::from_secs(1200),
        16 * 1024 * 1024,
        || check_expanding_size(directory, cancel),
    )?;
    verify_extracted_tree(directory, cancel)
}
fn check_expanding_size(directory: &Path, cancel: &AtomicBool) -> Result<()> {
    let mut pending = vec![directory.to_path_buf()];
    let mut size = 0u64;
    let mut count = 0usize;
    while let Some(path) = pending.pop() {
        transport::check_cancel(cancel)?;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let meta = match fs::symlink_metadata(entry.path()) {
                Ok(meta) => meta,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e.into()),
            };
            count += 1;
            if meta.is_file() {
                size = size.saturating_add(meta.len());
            } else if meta.is_dir()
                && !meta.file_type().is_symlink()
                && fs::read_link(entry.path()).is_err()
            {
                pending.push(entry.path());
            }
            if count > 100_000 || size > 8 * 1024 * 1024 * 1024 {
                return Err(Error::Invalid(
                    "Expanded archive exceeds installation limits".into(),
                ));
            }
        }
    }
    Ok(())
}
fn verify_extracted_tree(directory: &Path, cancel: &AtomicBool) -> Result<()> {
    let root = directory.canonicalize()?;
    let mut stack = vec![root.clone()];
    let mut count = 0;
    let mut size = 0u64;
    while let Some(path) = stack.pop() {
        transport::check_cancel(cancel)?;
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            count += 1;
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)?;
            if !path.canonicalize()?.starts_with(&root) {
                return Err(Error::Invalid(
                    "Archive entry escapes installation directory".into(),
                ));
            }
            if meta.file_type().is_symlink() {
                if !path.canonicalize()?.starts_with(&root) {
                    return Err(Error::Invalid(
                        "Archive link escapes installation directory".into(),
                    ));
                }
            } else if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                size = size.saturating_add(meta.len());
            } else {
                return Err(Error::Invalid(
                    "Archive contains unsupported special files".into(),
                ));
            }
            if count > 100_000 || size > 8 * 1024 * 1024 * 1024 {
                return Err(Error::Invalid(
                    "Expanded archive exceeds installation limits".into(),
                ));
            }
        }
    }
    Ok(())
}
fn commit_install(
    store: &ConfigStore,
    id: &str,
    unpacked: &Path,
    storage: &Path,
    cancel: &AtomicBool,
) -> Result<Jdk> {
    let _lock = crate::shims::operation_lock(store)?;
    if store.load()?.jdks_dir.canonicalize()? != storage.canonicalize()? {
        return Err(Error::Invalid(
            "JDK storage changed during download; retry in the new location".into(),
        ));
    }
    let report = crate::scan::scan_paths(&[unpacked.to_path_buf()]);
    if report.jdks.len() != 1 {
        return Err(Error::Invalid(format!(
            "Expected one complete JDK, found {}; {}",
            report.jdks.len(),
            report.warnings.join("; ")
        )));
    }
    let source = &report.jdks[0];
    if source.arch != std::env::consts::ARCH {
        return Err(Error::Invalid(format!(
            "Package architecture {} does not match {}",
            source.arch,
            std::env::consts::ARCH
        )));
    }
    let relative = source
        .path
        .canonicalize()?
        .strip_prefix(unpacked.canonicalize()?)
        .map_err(|e| Error::Invalid(e.to_string()))?
        .to_path_buf();
    let root = storage.join(format!("jdeck-{id}"));
    if root.exists() {
        return Err(Error::Invalid("This package is already installed".into()));
    }
    transport::check_cancel(cancel)?;
    fs::rename(unpacked, &root)?;
    let committed = (|| {
        let jdk = crate::scan::inspect(&root.join(&relative), JdkSource::Managed)?;
        let record = InstallRecord {
            schema_version: 1,
            jdk_id: jdk.id.clone(),
            relative_home: relative,
            package_id: id.into(),
        };
        fs::write(
            root.join(".jdeck-install.json"),
            serde_json::to_vec_pretty(&record)?,
        )?;
        store.update(|config| {
            if config.jdks_dir.canonicalize()? != storage.canonicalize()? {
                return Err(Error::Invalid(
                    "JDK storage changed before installation commit".into(),
                ));
            }
            config.jdks.push(jdk.clone());
            Ok(())
        })?;
        Ok(jdk)
    })();
    if committed.is_err() {
        // Only the newly created, direct child package can be removed by rollback.
        if root.canonicalize()?.parent() != Some(storage.canonicalize()?.as_path()) {
            return Err(Error::Invalid(
                "Installation rollback path validation failed".into(),
            ));
        }
        fs::remove_dir_all(&root)?;
    }
    committed
}

#[cfg(test)]
mod tests {
    use super::*;
    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    #[test]
    fn foojay_response_keeps_major_and_jdk_version_as_distinct_fields() {
        // The upstream v3 README includes both fields in the same package.
        // Treating jdk_version as an alias would reject valid responses as duplicates.
        let response = serde_json::json!({"result":[{"id":"package-id", "major_version":11, "jdk_version":11, "distribution":"zulu", "java_version":"11.0.15+10", "operating_system":"macos", "architecture":"x64", "archive_type":"tar.gz", "filename":"jdk.tar.gz"}]});
        let packages: Envelope<Package> = serde_json::from_value(response).unwrap();
        assert_eq!(packages.result[0].major_version, 11);
    }
    #[test]
    fn optional_catalog_metadata_does_not_reject_unknown_sizes() {
        let base = serde_json::json!({"id":"package-id", "major_version":21,
            "distribution":"temurin", "java_version":"21.0.1", "operating_system":"windows",
            "architecture":"x64", "archive_type":"zip", "filename":"jdk.zip"});
        for size in [
            serde_json::Value::Null,
            serde_json::json!(-1),
            serde_json::json!(12345),
        ] {
            let mut value = base.clone();
            value["size"] = size.clone();
            value["free_use_in_production"] = serde_json::Value::Null;
            let package: Package = serde_json::from_value(value).unwrap();
            assert_eq!(package.size, size.as_i64().unwrap_or(0).max(0) as u64);
            assert!(!package.free_use_in_production);
        }
        let package: Package = serde_json::from_value(base).unwrap();
        assert_eq!(package.size, 0);
    }
    #[test]
    fn unsafe_real_tar_is_rejected_before_extraction() {
        let temp = tempfile::tempdir().unwrap();
        let output = temp.path().join("unpacked");
        fs::create_dir(&output).unwrap();
        let mut header = [0u8; 512];
        let name = b"../escape";
        header[..name.len()].copy_from_slice(name);
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        header[124..136].copy_from_slice(b"00000000000\0");
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].fill(b' ');
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        let sum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
        header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let mut bytes = header.to_vec();
        bytes.extend([0u8; 1024]);
        let archive = temp.path().join("unsafe.tar");
        fs::write(&archive, bytes).unwrap();
        assert!(extract_archive(&archive, &output, &AtomicBool::new(false)).is_err());
        assert!(!temp.path().join("escape").exists());
        assert_eq!(fs::read_dir(output).unwrap().count(), 0);
    }
    #[test]
    fn checksum_and_path_guards() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        fs::write(temp.path(), b"abc").unwrap();
        assert!(verify_sha256(temp.path(), ABC, &AtomicBool::new(false)).is_ok());
        assert!(verify_sha256(temp.path(), &"0".repeat(64), &AtomicBool::new(false)).is_err());
        assert!(matches!(
            verify_sha256(temp.path(), ABC, &AtomicBool::new(true)),
            Err(Error::Cancelled)
        ));
        for value in [
            "../../escape",
            "/etc/passwd",
            "C:/escape",
            "a\\..\\escape",
            "x/../y",
        ] {
            assert!(!safe_archive_path(value));
        }
        assert!(safe_archive_path("./vendor.jdk/Contents/Home/bin/java"));
        assert_eq!(
            checksum_from_file(&format!("{ABC} *jdk.zip"), "jdk.zip"),
            Some(ABC.into())
        );
        assert!(checksum_from_file(&format!("{ABC} other.zip"), "jdk.zip").is_none());
    }
    #[test]
    fn real_archives_install_bundle_and_managed_removal() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("profile"));
        let config = store.initialize().unwrap();
        fs::create_dir_all(&config.jdks_dir).unwrap();
        let fixture = temp.path().join("fixture");
        let home = fixture.join("vendor.jdk/Contents/Home");
        fs::create_dir_all(home.join("bin")).unwrap();
        fs::create_dir(home.join("lib")).unwrap();
        for name in ["java", "javac"] {
            fs::write(
                home.join(format!("bin/{name}{}", std::env::consts::EXE_SUFFIX)),
                b"fixture",
            )
            .unwrap();
        }
        fs::write(
            home.join("release"),
            format!(
                "JAVA_VERSION=\"21.0.1\"\nIMPLEMENTOR=\"Test Vendor\"\nOS_ARCH=\"{}\"\n",
                std::env::consts::ARCH
            ),
        )
        .unwrap();
        fs::write(home.join("lib/modules"), b"fixture runtime").unwrap();
        for extension in ["zip", "tar.gz"] {
            let archive = temp.path().join(format!("fixture.{extension}"));
            transport::capture(
                crate::platform::java_command(&crate::desktop::tar_executable())
                    .arg("-a")
                    .arg("-cf")
                    .arg(&archive)
                    .arg("-C")
                    .arg(&fixture)
                    .arg("vendor.jdk"),
                &AtomicBool::new(false),
                Duration::from_secs(20),
                1024 * 1024,
            )
            .unwrap();
            let unpacked = tempfile::tempdir_in(&config.jdks_dir).unwrap();
            extract_archive(&archive, unpacked.path(), &AtomicBool::new(false)).unwrap();
            let jdk = commit_install(
                &store,
                extension,
                unpacked.path(),
                &config.jdks_dir,
                &AtomicBool::new(false),
            )
            .unwrap();
            assert!(jdk.path.ends_with("vendor.jdk/Contents/Home"));
            assert_eq!(jdk.source, JdkSource::Managed);
            crate::management::remove_jdk(&store, &jdk.id).unwrap();
            assert!(!jdk.path.exists());
        }
    }
}
