mod cache;
mod install;
mod xml;

#[cfg(test)]
mod tests;

pub use cache::*;
pub use install::*;
use xml::*;

use crate::{config::ConfigStore, Error, Result};
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MANAGED_BEGIN: &str = "<!-- JDeck managed mirror -->";
const MANAGED_END: &str = "<!-- /JDeck managed mirror -->";
const BACKUP_LIMIT: usize = 30;

fn io(operation: &str, path: &Path, error: std::io::Error) -> Error {
    Error::Io(std::io::Error::new(
        error.kind(),
        format!("{operation} {}: {error}", path.display()),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MirrorPreset {
    Official,
    Aliyun,
    Tencent,
    Huawei,
    Custom,
}

impl MirrorPreset {
    fn coordinates(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::Official | Self::Custom => None,
            Self::Aliyun => Some(("jdeck-aliyun", "https://maven.aliyun.com/repository/public")),
            Self::Tencent => Some((
                "jdeck-tencent",
                "https://mirrors.cloud.tencent.com/nexus/repository/maven-public/",
            )),
            Self::Huawei => Some((
                "jdeck-huawei",
                "https://repo.huaweicloud.com/repository/maven/",
            )),
        }
    }

    fn from_url(url: &str) -> Self {
        match url.trim_end_matches('/') {
            "https://maven.aliyun.com/repository/public"
            | "https://maven.aliyun.com/repository/central" => Self::Aliyun,
            "https://mirrors.cloud.tencent.com/nexus/repository/maven-public" => Self::Tencent,
            "https://repo.huaweicloud.com/repository/maven" => Self::Huawei,
            _ => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenMirror {
    pub id: String,
    pub name: Option<String>,
    pub url: String,
    pub mirror_of: String,
    pub managed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MavenStatus {
    pub settings_path: PathBuf,
    pub settings_exists: bool,
    pub preset: MirrorPreset,
    pub mirrors: Vec<MavenMirror>,
    pub local_repository: PathBuf,
    pub local_repository_text: String,
    pub local_repository_size: Option<u64>,
    pub local_repository_error: Option<String>,
    pub mvn_path: Option<PathBuf>,
    pub mvn_version: Option<String>,
    pub mvn_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MavenBackup {
    pub id: String,
    pub backup_path: Option<PathBuf>,
    pub original_exists: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct BackupReceipt {
    settings_path: PathBuf,
    original_exists: bool,
    after_exists: bool,
}

pub fn inspect_maven(profile_home: &Path) -> Result<MavenStatus> {
    let path = std::env::var_os("PATH");
    inspect_maven_with_path(profile_home, path)
}

fn inspect_maven_with_path(profile_home: &Path, path: Option<OsString>) -> Result<MavenStatus> {
    let settings_path = profile_home.join(".m2").join("settings.xml");
    let xml = read_utf8_if_exists(&settings_path)?;
    let elements = xml.as_deref().map(parse_xml).transpose()?;
    let settings = elements.as_deref().and_then(|items| {
        items
            .iter()
            .find(|element| element.name == "settings" && element.parent.is_none())
    });
    let (mirrors, local_text) = if let (Some(source), Some(settings), Some(elements)) =
        (xml.as_deref(), settings, elements.as_deref())
    {
        let mirrors = elements
            .iter()
            .filter(|element| {
                element.name == "mirror" && element.parent.as_deref() == Some("mirrors")
            })
            .filter(|element| contained_in_settings(element, settings, elements))
            .map(|element| parse_mirror(source, element, elements))
            .collect::<Result<Vec<_>>>()?;
        let local = direct_child(elements, settings, "localRepository")
            .map(|element| {
                decode_xml_text(source[element.content_start..element.content_end].trim())
            })
            .transpose()?;
        (mirrors, local)
    } else {
        (Vec::new(), None)
    };
    let local_text = local_text.unwrap_or_else(|| "~/.m2/repository".to_string());
    let local_repository = resolve_local_repository(profile_home, &local_text);
    let (local_repository_size, local_repository_error) = match directory_size(&local_repository) {
        Ok(size) => (Some(size), None),
        Err(error) => (None, Some(error.to_string())),
    };
    let preset = detect_preset(&mirrors);
    let mvn_path = find_mvn_in_path(path);
    let (mvn_version, mvn_error) = match &mvn_path {
        Some(executable) => match mvn_version(executable) {
            Ok(version) => (Some(version), None),
            Err(error) => (None, Some(error.to_string())),
        },
        None => (
            None,
            Some("PATH 中未找到 mvn；JDeck 仍可编辑 settings.xml。".to_string()),
        ),
    };
    Ok(MavenStatus {
        settings_path,
        settings_exists: xml.is_some(),
        preset,
        mirrors,
        local_repository,
        local_repository_text: local_text,
        local_repository_size,
        local_repository_error,
        mvn_path,
        mvn_version,
        mvn_error,
    })
}

pub fn update_maven_settings(
    store: &ConfigStore,
    profile_home: &Path,
    preset: Option<MirrorPreset>,
    local_repository: Option<PathBuf>,
) -> Result<MavenStatus> {
    if preset.is_none() && local_repository.is_none() {
        return Err(Error::Invalid("至少提供镜像源或本地仓库路径".to_string()));
    }
    if matches!(preset, Some(MirrorPreset::Custom)) {
        return Err(Error::Invalid(
            "custom 仅用于识别现有配置；请选择四个预设之一".to_string(),
        ));
    }
    if let Some(path) = &local_repository {
        if !path.is_absolute() {
            return Err(Error::Invalid("Maven 本地仓库必须使用绝对路径".to_string()));
        }
    }
    let lock_path = store.home().join("locks").join("maven-settings.lock");
    ensure_parent(&lock_path)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| io("create Maven settings lock", &lock_path, e))?;
    lock.lock_exclusive()
        .map_err(|e| io("lock Maven settings", &lock_path, e))?;
    let result = update_maven_locked(store, profile_home, preset, local_repository);
    let _ = fs2::FileExt::unlock(&lock);
    result
}

fn update_maven_locked(
    store: &ConfigStore,
    profile_home: &Path,
    preset: Option<MirrorPreset>,
    local_repository: Option<PathBuf>,
) -> Result<MavenStatus> {
    let settings_path = profile_home.join(".m2").join("settings.xml");
    let before = read_bytes_if_exists(&settings_path)?;
    let mut xml = match &before {
        Some(bytes) => String::from_utf8(bytes.clone())
            .map_err(|_| Error::Invalid("settings.xml 必须是 UTF-8".to_string()))?,
        None => "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<settings>\n</settings>\n".to_string(),
    };
    if let Some(path) = local_repository {
        xml = update_local_repository(&xml, &path)?;
    }
    if let Some(preset) = preset {
        xml = update_mirror(&xml, preset)?;
    }
    let after = xml.into_bytes();
    if before.as_deref() != Some(after.as_slice()) {
        create_backup(store, &settings_path, before, Some(after.clone()))?;
        write_atomic(&settings_path, &after)?;
        prune_backups(store)?;
    }
    inspect_maven(profile_home)
}

pub fn list_maven_backups(store: &ConfigStore) -> Result<Vec<MavenBackup>> {
    let mut backups = Vec::new();
    let directory = store.home().join("backups");
    if !directory.is_dir() {
        return Ok(backups);
    }
    for entry in fs::read_dir(&directory).map_err(|e| io("list Maven backups", &directory, e))? {
        let path = entry
            .map_err(|e| io("read Maven backup entry", &directory, e))?
            .path();
        let Some(id) = path
            .file_stem()
            .and_then(OsStr::to_str)
            .and_then(valid_backup_id)
        else {
            continue;
        };
        if path.extension().and_then(OsStr::to_str) != Some("json") {
            continue;
        }
        let receipt: BackupReceipt = serde_json::from_slice(
            &fs::read(&path).map_err(|e| io("read Maven backup receipt", &path, e))?,
        )?;
        let original = original_backup_path(store, id);
        backups.push(MavenBackup {
            backup_path: receipt.original_exists.then_some(original),
            original_exists: receipt.original_exists,
            id: id.to_string(),
        });
    }
    backups.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(backups)
}

pub fn restore_maven_backup(
    store: &ConfigStore,
    profile_home: &Path,
    id: &str,
) -> Result<MavenStatus> {
    let id =
        valid_backup_id(id).ok_or_else(|| Error::Invalid("无效的 Maven 备份 ID".to_string()))?;
    let lock_path = store.home().join("locks").join("maven-settings.lock");
    ensure_parent(&lock_path)?;
    let lock = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(&lock_path)
        .map_err(|e| io("create Maven settings lock", &lock_path, e))?;
    lock.lock_exclusive()
        .map_err(|e| io("lock Maven settings", &lock_path, e))?;
    let result = restore_maven_locked(store, profile_home, id);
    let _ = fs2::FileExt::unlock(&lock);
    result
}

fn restore_maven_locked(store: &ConfigStore, profile_home: &Path, id: &str) -> Result<MavenStatus> {
    let settings_path = profile_home.join(".m2").join("settings.xml");
    let receipt_path = backup_receipt_path(store, id);
    let receipt: BackupReceipt = serde_json::from_slice(
        &fs::read(&receipt_path).map_err(|e| io("read Maven backup receipt", &receipt_path, e))?,
    )?;
    if receipt.settings_path != settings_path {
        return Err(Error::Invalid(
            "备份属于另一个用户目录，已停止恢复".to_string(),
        ));
    }
    let after_path = after_backup_path(store, id);
    let after = read_bytes_if_exists(&after_path)?;
    if after.is_some() != receipt.after_exists {
        return Err(Error::Invalid(
            "备份的 after 快照缺失，已停止恢复".to_string(),
        ));
    }
    let current = read_bytes_if_exists(&settings_path)?;
    if current != after {
        return Err(Error::Invalid(
            "settings.xml 在本次备份后已有后续编辑，已停止恢复以避免覆盖".to_string(),
        ));
    }
    let original_path = original_backup_path(store, id);
    let original = read_bytes_if_exists(&original_path)?;
    if original.is_some() != receipt.original_exists {
        return Err(Error::Invalid(
            "原始 settings.xml 备份缺失，已停止恢复".to_string(),
        ));
    }
    create_backup(store, &settings_path, current, original.clone())?;
    if let Some(bytes) = original {
        write_atomic(&settings_path, &bytes)?;
    } else if settings_path.exists() {
        fs::remove_file(&settings_path)
            .map_err(|e| io("restore absent Maven settings", &settings_path, e))?;
    }
    prune_backups(store)?;
    inspect_maven(profile_home)
}

fn create_backup(
    store: &ConfigStore,
    settings_path: &Path,
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
) -> Result<String> {
    let id = unique_id();
    let original_path = original_backup_path(store, &id);
    let after_path = after_backup_path(store, &id);
    if let Some(bytes) = &before {
        write_atomic(&original_path, bytes)?;
    }
    if let Some(bytes) = &after {
        write_atomic(&after_path, bytes)?;
    }
    let receipt = BackupReceipt {
        settings_path: settings_path.to_path_buf(),
        original_exists: before.is_some(),
        after_exists: after.is_some(),
    };
    let bytes = serde_json::to_vec_pretty(&receipt)?;
    write_atomic(&backup_receipt_path(store, &id), &bytes)?;
    Ok(id)
}

fn prune_backups(store: &ConfigStore) -> Result<()> {
    let backups = list_maven_backups(store)?;
    for backup in backups.into_iter().skip(BACKUP_LIMIT) {
        for path in [
            backup_receipt_path(store, &backup.id),
            original_backup_path(store, &backup.id),
            after_backup_path(store, &backup.id),
        ] {
            if path.exists() {
                fs::remove_file(&path).map_err(|e| io("prune Maven backup", &path, e))?;
            }
        }
    }
    Ok(())
}

fn update_local_repository(xml: &str, path: &Path) -> Result<String> {
    let expanded = expand_self_closing_settings(xml)?;
    let xml = expanded.as_deref().unwrap_or(xml);
    let elements = parse_xml(xml)?;
    let settings = root_settings(&elements)?;
    let replacements = direct_children(&elements, settings, "localRepository");
    if replacements.len() > 1 {
        return Err(Error::Invalid(
            "settings.xml 含多个 localRepository".to_string(),
        ));
    }
    let element = format!(
        "<localRepository>{}</localRepository>",
        encode_xml(&path.to_string_lossy())
    );
    if let Some(existing) = replacements.first() {
        return Ok(replace_range(xml, existing.start, existing.end, &element));
    }
    let insertion = format!("\n  {element}");
    Ok(replace_range(
        xml,
        settings.content_start,
        settings.content_start,
        &insertion,
    ))
}

fn update_mirror(xml: &str, preset: MirrorPreset) -> Result<String> {
    let expanded = expand_self_closing_settings(xml)?;
    let xml = expanded.as_deref().unwrap_or(xml);
    let _ = parse_xml(xml)?;
    let begin_count = xml.matches(MANAGED_BEGIN).count();
    let end_count = xml.matches(MANAGED_END).count();
    if begin_count != end_count || begin_count > 1 {
        return Err(Error::Invalid(
            "JDeck mirror 标记残缺或重复，请从备份恢复".to_string(),
        ));
    }
    let mut updated = xml.to_string();
    if begin_count == 1 {
        let begin = updated.find(MANAGED_BEGIN).unwrap_or(0);
        let line_start = updated[..begin]
            .rfind('\n')
            .map(|index| index + 1)
            .unwrap_or(0);
        let start = if updated[line_start..begin].trim().is_empty() {
            line_start
        } else {
            begin
        };
        let marker_end = updated.find(MANAGED_END).unwrap_or(begin) + MANAGED_END.len();
        let end = if updated[marker_end..].starts_with("\r\n") {
            marker_end + 2
        } else if updated[marker_end..].starts_with('\n') {
            marker_end + 1
        } else {
            marker_end
        };
        updated.replace_range(start..end, "");
    }
    let Some((id, url)) = preset.coordinates() else {
        return Ok(updated);
    };
    let elements = parse_xml(&updated)?;
    let settings = root_settings(&elements)?;
    let mirror = managed_mirror(id, url);
    let mirrors = direct_children(&elements, settings, "mirrors");
    if mirrors.len() > 1 {
        return Err(Error::Invalid(
            "settings.xml 含多个 mirrors 元素".to_string(),
        ));
    }
    if let Some(existing) = mirrors.first() {
        if existing.self_closing {
            // `<mirrors/>` has no content range; inserting after it would place the
            // mirror outside <mirrors>. Expand it while preserving any prefix.
            let tag = &updated[existing.start..existing.end];
            let qualified = tag
                .trim_start_matches('<')
                .split(|c: char| c.is_whitespace() || c == '/' || c == '>')
                .next()
                .unwrap_or("mirrors")
                .to_string();
            let open = tag
                .rfind('/')
                .map(|slash| tag[..slash].trim_end().to_string())
                .unwrap_or_else(|| format!("<{qualified}"));
            return Ok(replace_range(
                &updated,
                existing.start,
                existing.end,
                &format!("{open}>\n{mirror}\n  </{qualified}>"),
            ));
        }
        Ok(replace_range(
            &updated,
            existing.content_start,
            existing.content_start,
            &format!("\n{mirror}"),
        ))
    } else {
        let insertion = format!("\n  <mirrors>\n{mirror}\n  </mirrors>");
        Ok(replace_range(
            &updated,
            settings.content_start,
            settings.content_start,
            &insertion,
        ))
    }
}

fn managed_mirror(id: &str, url: &str) -> String {
    format!(
        "    {MANAGED_BEGIN}\n    <mirror>\n      <id>{id}</id>\n      <name>JDeck · {id}</name>\n      <url>{url}</url>\n      <mirrorOf>central</mirrorOf>\n    </mirror>\n    {MANAGED_END}"
    )
}

fn parse_mirror(source: &str, mirror: &Element, elements: &[Element]) -> Result<MavenMirror> {
    let value = |name: &str| -> Result<String> {
        Ok(direct_child(elements, mirror, name)
            .map(|element| {
                decode_xml_text(source[element.content_start..element.content_end].trim())
            })
            .transpose()?
            .unwrap_or_default())
    };
    let start = mirror.start;
    let end = mirror.end;
    let before = &source[..start];
    let after = &source[end..];
    let managed =
        before.trim_end().ends_with(MANAGED_BEGIN) && after.trim_start().starts_with(MANAGED_END);
    Ok(MavenMirror {
        id: value("id")?,
        name: Some(value("name")?).filter(|value| !value.is_empty()),
        url: value("url")?,
        mirror_of: value("mirrorOf")?,
        managed,
    })
}

fn detect_preset(mirrors: &[MavenMirror]) -> MirrorPreset {
    if let Some(managed) = mirrors.iter().find(|mirror| mirror.managed) {
        return MirrorPreset::from_url(&managed.url);
    }
    if let Some(mirror) = mirrors
        .iter()
        .find(|mirror| covers_central(&mirror.mirror_of))
    {
        MirrorPreset::from_url(&mirror.url)
    } else {
        MirrorPreset::Official
    }
}

fn covers_central(value: &str) -> bool {
    value
        .split(',')
        .any(|item| matches!(item.trim(), "central" | "*" | "external:*"))
}

fn resolve_local_repository(profile_home: &Path, value: &str) -> PathBuf {
    let expanded = value.replace("${user.home}", &profile_home.to_string_lossy());
    if expanded == "~/.m2/repository" || expanded.is_empty() {
        return profile_home.join(".m2").join("repository");
    }
    let path = PathBuf::from(expanded);
    if path.is_absolute() {
        path
    } else {
        profile_home.join(".m2").join(path)
    }
}

fn directory_size(path: &Path) -> Result<u64> {
    if !path.exists() {
        return Ok(0);
    }
    let mut pending = vec![path.to_path_buf()];
    let mut total = 0u64;
    while let Some(directory) = pending.pop() {
        for entry in
            fs::read_dir(&directory).map_err(|e| io("read Maven repository", &directory, e))?
        {
            let entry = entry.map_err(|e| io("read Maven repository entry", &directory, e))?;
            let file_type = entry
                .file_type()
                .map_err(|e| io("read Maven repository metadata", &entry.path(), e))?;
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                pending.push(entry.path());
            } else if file_type.is_file() {
                total = total.saturating_add(
                    entry
                        .metadata()
                        .map_err(|e| io("size Maven artifact", &entry.path(), e))?
                        .len(),
                );
            }
        }
    }
    Ok(total)
}

fn find_mvn_in_path(path: Option<OsString>) -> Option<PathBuf> {
    let candidates: &[&str] = if cfg!(windows) {
        &["mvn.cmd", "mvn.bat", "mvn.exe", "mvn"]
    } else {
        &["mvn"]
    };
    for directory in std::env::split_paths(&path?) {
        for name in candidates {
            let candidate = directory.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn mvn_version(executable: &Path) -> Result<String> {
    #[cfg(target_os = "windows")]
    let extension = executable.extension().and_then(OsStr::to_str).unwrap_or("");
    #[cfg(target_os = "windows")]
    let mut command = if matches!(extension.to_ascii_lowercase().as_str(), "cmd" | "bat") {
        let mut command = crate::platform::java_command(Path::new("cmd.exe"));
        command.args(["/D", "/S", "/C"]).arg(executable);
        command
    } else {
        crate::platform::java_command(executable)
    };
    #[cfg(not(target_os = "windows"))]
    let mut command = crate::platform::java_command(executable);
    command.arg("--version");
    let output = command
        .output()
        .map_err(|e| io("run mvn --version", executable, e))?;
    if !output.status.success() {
        return Err(Error::Invalid(format!(
            "mvn --version 退出码 {:?}",
            output.status.code()
        )));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.lines().next().unwrap_or("mvn").trim().to_string())
}

fn read_utf8_if_exists(path: &Path) -> Result<Option<String>> {
    read_bytes_if_exists(path)?
        .map(|bytes| {
            String::from_utf8(bytes)
                .map_err(|_| Error::Invalid("settings.xml 必须是 UTF-8".to_string()))
        })
        .transpose()
}

fn read_bytes_if_exists(path: &Path) -> Result<Option<Vec<u8>>> {
    if !path.exists() {
        return Ok(None);
    }
    let mut file = File::open(path).map_err(|e| io("read XML file", path, e))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|e| io("read XML bytes", path, e))?;
    Ok(Some(bytes))
}

fn write_atomic(path: &Path, contents: &[u8]) -> Result<()> {
    ensure_parent(path)?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| io("create atomic XML temp", parent, e))?;
    temporary
        .write_all(contents)
        .map_err(|e| io("write atomic XML temp", parent, e))?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|e| io("flush atomic XML temp", parent, e))?;
    temporary
        .persist(path)
        .map_err(|e| io("atomically replace XML file", path, e.error))?;
    Ok(())
}

fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io("create parent directory", parent, e))?;
    }
    Ok(())
}

pub(super) fn unique_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{}-{nanos}", std::process::id())
}

fn valid_backup_id(value: &str) -> Option<&str> {
    let id = value.strip_prefix("maven-settings-").unwrap_or(value);
    if !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-') {
        Some(id)
    } else {
        None
    }
}

fn backup_receipt_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.json"))
}

fn original_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.xml"))
}

fn after_backup_path(store: &ConfigStore, id: &str) -> PathBuf {
    store
        .home()
        .join("backups")
        .join(format!("maven-settings-{id}.after.xml"))
}
