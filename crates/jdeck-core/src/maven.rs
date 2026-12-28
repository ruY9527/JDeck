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

#[derive(Debug)]
struct Element {
    name: String,
    parent: Option<String>,
    start: usize,
    content_start: usize,
    content_end: usize,
    end: usize,
    self_closing: bool,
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

fn parse_xml(source: &str) -> Result<Vec<Element>> {
    let bytes = source.as_bytes();
    let mut cursor = 0usize;
    let mut stack: Vec<(String, usize, usize)> = Vec::new();
    let mut elements = Vec::new();
    while cursor < bytes.len() {
        let Some(relative) = source[cursor..].find('<') else {
            break;
        };
        let start = cursor + relative;
        if source[start..].starts_with("<!--") {
            cursor = find_after(source, start + 4, "-->")?;
            continue;
        }
        if source[start..].starts_with("<![CDATA[") {
            cursor = find_after(source, start + 9, "]]>")?;
            continue;
        }
        if source[start..].starts_with("<?") {
            cursor = find_after(source, start + 2, "?>")?;
            continue;
        }
        if source[start..].starts_with("<!") {
            cursor = find_after(source, start + 2, ">")?;
            continue;
        }
        let end = tag_end(source, start + 1)?;
        let inner = source[start + 1..end].trim();
        if let Some(closing) = inner.strip_prefix('/') {
            let name = local_name(closing.trim());
            let (open_name, open_start, content_start) = stack
                .pop()
                .ok_or_else(|| Error::Invalid(format!("XML 存在多余的 </{name}>")))?;
            if name != open_name {
                return Err(Error::Invalid(format!(
                    "XML 标签不匹配：<{open_name}> 与 </{name}>"
                )));
            }
            let parent = stack.last().map(|item| item.0.clone());
            elements.push(Element {
                name,
                parent,
                start: open_start,
                content_start,
                content_end: start,
                end: end + 1,
                self_closing: false,
            });
        } else {
            let self_closing = inner.ends_with('/');
            let body = inner.trim_end_matches('/').trim();
            let name = local_name(body);
            if name.is_empty() {
                return Err(Error::Invalid("XML 存在空标签".to_string()));
            }
            if self_closing {
                let parent = stack.last().map(|item| item.0.clone());
                elements.push(Element {
                    name,
                    parent,
                    start,
                    content_start: end + 1,
                    content_end: end + 1,
                    end: end + 1,
                    self_closing: true,
                });
            } else {
                stack.push((name, start, end + 1));
            }
        }
        cursor = end + 1;
    }
    if let Some((name, _, _)) = stack.last() {
        return Err(Error::Invalid(format!("XML 标签 <{name}> 未闭合")));
    }
    Ok(elements)
}

fn local_name(value: &str) -> String {
    let name = value
        .split(|character: char| character.is_whitespace() || character == '/' || character == '>')
        .next()
        .unwrap_or("");
    name.rsplit(':').next().unwrap_or(name).to_string()
}

fn tag_end(source: &str, mut cursor: usize) -> Result<usize> {
    let bytes = source.as_bytes();
    let mut quote = None;
    while cursor < bytes.len() {
        let character = bytes[cursor] as char;
        if matches!(character, '\'' | '"') {
            if quote == Some(character) {
                quote = None;
            } else if quote.is_none() {
                quote = Some(character);
            }
        } else if character == '>' && quote.is_none() {
            return Ok(cursor);
        }
        cursor += 1;
    }
    Err(Error::Invalid("XML 标签缺少 >".to_string()))
}

fn find_after(source: &str, start: usize, needle: &str) -> Result<usize> {
    source[start..]
        .find(needle)
        .map(|index| start + index + needle.len())
        .ok_or_else(|| Error::Invalid(format!("XML 缺少 {needle}")))
}

fn expand_self_closing_settings(xml: &str) -> Result<Option<String>> {
    let elements = parse_xml(xml)?;
    let root = root_settings(&elements)?;
    if !root.self_closing {
        return Ok(None);
    }
    let tag = &xml[root.start..root.end];
    let slash = tag
        .rfind('/')
        .ok_or_else(|| Error::Invalid("无效 settings 根元素".to_string()))?;
    let qualified_name = tag
        .trim_start_matches('<')
        .split(|character: char| character.is_whitespace() || character == '/' || character == '>')
        .next()
        .unwrap_or("settings");
    let expanded = format!("{}></{qualified_name}>", &tag[..slash]);
    Ok(Some(replace_range(xml, root.start, root.end, &expanded)))
}

fn root_settings(elements: &[Element]) -> Result<&Element> {
    elements
        .iter()
        .find(|element| element.name == "settings" && element.parent.is_none())
        .ok_or_else(|| Error::Invalid("settings.xml 缺少根 settings 元素".to_string()))
}

fn direct_children<'a>(elements: &'a [Element], parent: &Element, name: &str) -> Vec<&'a Element> {
    elements
        .iter()
        .filter(|element| {
            element.name == name
                && element.start >= parent.content_start
                && element.end <= parent.content_end
                && element.parent.as_deref() == Some(parent.name.as_str())
        })
        .collect()
}

fn direct_child<'a>(elements: &'a [Element], parent: &Element, name: &str) -> Option<&'a Element> {
    direct_children(elements, parent, name).into_iter().next()
}

fn contained_in_settings(element: &Element, settings: &Element, elements: &[Element]) -> bool {
    element.start >= settings.content_start
        && element.end <= settings.content_end
        && elements.iter().any(|parent| {
            parent.name == "mirrors"
                && parent.parent.as_deref() == Some("settings")
                && parent.start >= settings.content_start
                && parent.end <= settings.content_end
                && element.start >= parent.content_start
                && element.end <= parent.content_end
        })
}

fn replace_range(source: &str, start: usize, end: usize, replacement: &str) -> String {
    let mut result = String::with_capacity(source.len() + replacement.len());
    result.push_str(&source[..start]);
    result.push_str(replacement);
    result.push_str(&source[end..]);
    result
}

fn encode_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn decode_xml_text(value: &str) -> Result<String> {
    if let Some(cdata) = value
        .strip_prefix("<![CDATA[")
        .and_then(|text| text.strip_suffix("]]>"))
    {
        return Ok(cdata.to_string());
    }
    decode_xml(value)
}

fn decode_xml(value: &str) -> Result<String> {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(index) = rest.find('&') {
        output.push_str(&rest[..index]);
        let end = rest[index..]
            .find(';')
            .map(|offset| index + offset)
            .ok_or_else(|| Error::Invalid("XML 实体缺少分号".to_string()))?;
        let entity = &rest[index + 1..end];
        let decoded = match entity {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            value if value.starts_with("#x") => char::from_u32(
                u32::from_str_radix(&value[2..], 16)
                    .map_err(|_| Error::Invalid("无效 XML 实体".to_string()))?,
            )
            .ok_or_else(|| Error::Invalid("无效 XML 码点".to_string()))?,
            value if value.starts_with('#') => char::from_u32(
                value[1..]
                    .parse()
                    .map_err(|_| Error::Invalid("无效 XML 实体".to_string()))?,
            )
            .ok_or_else(|| Error::Invalid("无效 XML 码点".to_string()))?,
            _ => return Err(Error::Invalid(format!("不支持的 XML 实体 &{entity};"))),
        };
        output.push(decoded);
        rest = &rest[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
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

fn unique_id() -> String {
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

// ---------------------------------------------------------------------------
// Maven multi-version management (v0.4.0 / M13)
// ---------------------------------------------------------------------------

use crate::{
    download,
    model::Config,
    transport::{self, CurlClient},
};
use sha2::{Digest, Sha512};
use std::sync::atomic::AtomicBool;

pub use crate::model::{MavenInstall, MavenSource};

/// A curated stable release. Checksums are verified against the Apache
/// `.sha512` sidecar (HTTPS) before extraction; `sha512` may pin a value when
/// one has been recorded locally.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenCatalogEntry {
    pub version: String,
    pub archive: String,
    pub official_url: String,
    pub mirror_url: String,
    pub checksum_url: String,
    pub mirror_checksum_url: String,
    pub sha512: Option<String>,
}

pub fn maven_catalog() -> Vec<MavenCatalogEntry> {
    ["3.9.9", "3.9.8", "3.8.8", "3.6.3"]
        .into_iter()
        .map(|version| {
            let archive = format!("apache-maven-{version}-bin.tar.gz");
            let official_url = format!(
                "https://archive.apache.org/dist/maven/maven-3/{version}/binaries/{archive}"
            );
            let mirror_url = format!(
                "https://mirrors.aliyun.com/apache/maven/maven-3/{version}/binaries/{archive}"
            );
            MavenCatalogEntry {
                version: version.into(),
                archive,
                official_url: official_url.clone(),
                mirror_checksum_url: format!("{mirror_url}.sha512"),
                mirror_url,
                checksum_url: format!("{official_url}.sha512"),
                sha512: None,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenProgress {
    pub stage: String,
    pub bytes: u64,
    pub total: Option<u64>,
    pub speed: u64,
}

impl MavenProgress {
    fn stage(name: &str) -> Self {
        Self {
            stage: name.into(),
            bytes: 0,
            total: None,
            speed: 0,
        }
    }
}

/// Stable, path-scoped identifier for an imported distribution.
fn maven_id(version: &str, path: &Path) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hasher);
    let suffix = format!("{:08x}", hasher.finish() as u32);
    format!("maven-{version}-{suffix}")
}

/// Parse the exact version from `lib/maven-core-<version>.jar`.
pub fn parse_maven_core_version(directory: &Path) -> Result<String> {
    let lib = directory.join("lib");
    let mut versions = Vec::new();
    for entry in fs::read_dir(&lib).map_err(|error| io("read Maven lib", &lib, error))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix("maven-core-") else {
            continue;
        };
        let Some(version) = rest.strip_suffix(".jar") else {
            continue;
        };
        if version.is_empty()
            || !version
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'))
        {
            continue;
        }
        versions.push(version.to_string());
    }
    versions.sort();
    versions.dedup();
    match versions.as_slice() {
        [version] => Ok(version.clone()),
        [] => Err(Error::Invalid(format!(
            "No maven-core-<version>.jar found in {}",
            lib.display()
        ))),
        _ => Err(Error::Invalid(format!(
            "Multiple Maven core versions found in {}",
            lib.display()
        ))),
    }
}

fn healthy_maven(path: &Path) -> Result<String> {
    // Apache Maven ships `bin/mvn` on Unix and `bin/mvn.cmd` on Windows; there
    // is no `mvn.exe`, so the native executable suffix must not be appended.
    #[cfg(target_os = "windows")]
    let script = path.join("bin").join("mvn.cmd");
    #[cfg(not(target_os = "windows"))]
    let script = path.join("bin").join("mvn");
    if !script.is_file() {
        return Err(Error::Invalid(format!(
            "Maven is missing its launcher: {}",
            path.display()
        )));
    }
    parse_maven_core_version(path)
}

pub fn mavens_dir(store: &ConfigStore) -> Result<PathBuf> {
    let config = store.load()?;
    Ok(config
        .mavens_dir
        .unwrap_or_else(|| store.home().join("mavens")))
}

pub fn list_mavens(store: &ConfigStore) -> Result<Vec<MavenInstall>> {
    Ok(store.load()?.mavens)
}

pub fn active_maven(store: &ConfigStore) -> Result<Option<MavenInstall>> {
    let config = store.load()?;
    Ok(config
        .active_maven_id
        .as_ref()
        .and_then(|id| config.mavens.iter().find(|maven| &maven.id == id).cloned()))
}

/// Register a local Maven distribution. Re-importing the same directory is
/// idempotent; a different directory with the same version gets a unique ID.
pub fn import_maven(store: &ConfigStore, directory: &Path) -> Result<MavenInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    let path = directory
        .canonicalize()
        .map_err(|error| io("open Maven", directory, error))?;
    if !path.is_dir() {
        return Err(Error::Invalid("Maven directory is missing".into()));
    }
    let version = healthy_maven(&path)?;
    let existing = store.load()?.mavens;
    if let Some(found) = existing.iter().find(|maven| {
        crate::model::platform_path_key(&maven.path) == crate::model::platform_path_key(&path)
    }) {
        return Ok(found.clone());
    }
    let id = if existing.iter().any(|maven| maven.version == version) {
        maven_id(&version, &path)
    } else {
        format!("maven-{version}")
    };
    let install = MavenInstall {
        id,
        name: format!("Apache Maven {version}"),
        version,
        path: path.clone(),
        source: MavenSource::Imported,
        size_bytes: directory_size(&path).unwrap_or(0),
    };
    store.update(|config| {
        config.mavens.push(install.clone());
        Ok(())
    })?;
    Ok(install)
}

fn parse_checksum(text: &str) -> Option<String> {
    for line in text.lines() {
        let digest = line.split_whitespace().next().unwrap_or_default();
        if digest.len() == 128 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Some(digest.to_ascii_lowercase());
        }
    }
    None
}

fn verify_sha512(path: &Path, expected: &str) -> Result<()> {
    if expected.len() != 128 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::Invalid("Invalid SHA-512 digest".into()));
    }
    let mut file = File::open(path)?;
    let mut hasher = Sha512::new();
    let mut buffer = [0u8; 65536];
    loop {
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
    if actual != expected.to_ascii_lowercase() {
        return Err(Error::Invalid(format!(
            "SHA-512 mismatch: expected {expected}, got {actual}"
        )));
    }
    Ok(())
}

fn real_child_of(child: &Path, parent: &Path) -> Result<()> {
    if fs::read_link(child).is_ok() {
        return Err(Error::Invalid("Refusing to follow a directory link".into()));
    }
    let child = child
        .canonicalize()
        .map_err(|error| io("resolve", child, error))?;
    let parent = parent
        .canonicalize()
        .map_err(|error| io("resolve", parent, error))?;
    if child.parent() != Some(parent.as_path()) {
        return Err(Error::Invalid(
            "Maven directory must be a direct child of the managed directory".into(),
        ));
    }
    Ok(())
}

/// Download, verify, extract and register a curated Maven version. The archive
/// is never trusted until its SHA-512 sidecar has been checked over HTTPS.
pub fn install_maven(
    store: &ConfigStore,
    version: &str,
    use_mirror: bool,
    cancel: &AtomicBool,
    mut progress: impl FnMut(MavenProgress),
) -> Result<MavenInstall> {
    // The integration lock is only taken for the final commit: holding it for a
    // multi-minute download would block JDK switching, scans and imports.
    transport::check_cancel(cancel)?;
    let entry = maven_catalog()
        .into_iter()
        .find(|entry| entry.version == version)
        .ok_or_else(|| Error::Invalid(format!("Maven {version} is not in the curated catalog")))?;
    let config = store.load()?;
    progress(MavenProgress::stage("metadata"));
    let client = CurlClient::new(config.proxy.clone());
    let expected = match &entry.sha512 {
        Some(digest) => digest.clone(),
        None => {
            let checksum_url = if use_mirror {
                &entry.mirror_checksum_url
            } else {
                &entry.checksum_url
            };
            let text = String::from_utf8(client.get(checksum_url, cancel)?)
                .map_err(|error| Error::Invalid(error.to_string()))?;
            parse_checksum(&text)
                .ok_or_else(|| Error::Invalid("Checksum sidecar has no SHA-512 digest".into()))?
        }
    };
    let root = mavens_dir(store)?;
    fs::create_dir_all(&root)?;
    let staging = root.join(".jdeck-staging");
    fs::create_dir_all(&staging)?;
    real_child_of(&staging, &root)?;
    let archive = tempfile::NamedTempFile::new_in(&staging)?;
    let url = if use_mirror {
        &entry.mirror_url
    } else {
        &entry.official_url
    };
    client.download(url, archive.path(), cancel, |bytes, total, speed| {
        progress(MavenProgress {
            stage: "downloading".into(),
            bytes,
            total,
            speed: speed as u64,
        })
    })?;
    progress(MavenProgress::stage("verifying"));
    verify_sha512(archive.path(), &expected)?;
    progress(MavenProgress::stage("extracting"));
    let unpacked = tempfile::tempdir_in(&staging)?;
    download::extract_archive(archive.path(), unpacked.path(), cancel)?;
    let mut candidates = Vec::new();
    let mut stack = vec![unpacked.path().to_path_buf()];
    while let Some(directory) = stack.pop() {
        transport::check_cancel(cancel)?;
        if directory.join("bin").join("mvn").is_file() {
            candidates.push(directory);
            continue;
        }
        for item in fs::read_dir(&directory)? {
            let path = item?.path();
            let meta = fs::symlink_metadata(&path)?;
            if meta.is_dir() && !meta.file_type().is_symlink() {
                stack.push(path);
            }
        }
    }
    let source = candidates
        .into_iter()
        .next()
        .ok_or_else(|| Error::Invalid("Archive has no bin/mvn directory".into()))?;
    let detected = parse_maven_core_version(&source)?;
    if detected != version {
        return Err(Error::Invalid(format!(
            "Archive reports Maven {detected}, expected {version}"
        )));
    }
    progress(MavenProgress::stage("installing"));
    let install = commit_maven_install(store, version, &source, &root, cancel)?;
    progress(MavenProgress::stage("completed"));
    Ok(install)
}

fn commit_maven_install(
    store: &ConfigStore,
    version: &str,
    source: &Path,
    root: &Path,
    cancel: &AtomicBool,
) -> Result<MavenInstall> {
    let _lock = crate::shims::operation_lock(store)?;
    if fs::read_link(root).is_ok() {
        return Err(Error::Invalid("Refusing to follow a directory link".into()));
    }
    if mavens_dir(store)? != root {
        return Err(Error::Invalid(
            "Maven storage changed during installation; retry".into(),
        ));
    }
    let id = format!("maven-{version}");
    if id.contains(['/', '\\', '\0']) || id == "." || id == ".." {
        return Err(Error::Invalid("Invalid Maven version identifier".into()));
    }
    let target = root.join(&id);
    if target.parent() != Some(root) {
        return Err(Error::Invalid(
            "Maven directory must be a direct child of the managed directory".into(),
        ));
    }
    if target.exists() || store.load()?.mavens.iter().any(|maven| maven.id == id) {
        return Err(Error::Invalid(
            "This Maven version is already installed".into(),
        ));
    }
    let install = MavenInstall {
        id,
        name: format!("Apache Maven {version}"),
        version: version.to_string(),
        path: target.clone(),
        source: MavenSource::Managed,
        size_bytes: directory_size(source).unwrap_or(0),
    };
    transport::check_cancel(cancel)?;
    fs::rename(source, &target)?;
    if let Err(error) = real_child_of(&target, root).and_then(|()| {
        store.update(|config| {
            config.mavens.push(install.clone());
            Ok(())
        })
    }) {
        // Roll back the committed directory when validation or the config transaction fails.
        if target.exists() {
            let rollback = root.join(format!(".jdeck-rollback-{version}"));
            let _ = fs::rename(&target, &rollback);
            let _ = fs::remove_dir_all(&rollback);
        }
        return Err(error);
    }
    Ok(install)
}

fn safe_remove_tree(path: &Path) -> Result<()> {
    let mut stack = vec![path.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for item in fs::read_dir(&directory)? {
            let entry = item?;
            let meta = fs::symlink_metadata(entry.path())?;
            if meta.file_type().is_symlink() {
                return Err(Error::Invalid(format!(
                    "Refusing to delete a directory containing links: {}",
                    entry.path().display()
                )));
            }
            if meta.is_dir() {
                stack.push(entry.path());
            }
        }
    }
    fs::remove_dir_all(path)?;
    Ok(())
}

/// Remove a managed Maven; imported entries only lose their config record.
/// Active versions and project-bound versions are protected.
pub fn remove_maven(store: &ConfigStore, id: &str) -> Result<()> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .mavens
        .iter()
        .find(|maven| maven.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Maven".into()))?
        .clone();
    if config.active_maven_id.as_deref() == Some(id) {
        return Err(Error::Invalid("Cannot remove the active Maven".into()));
    }
    if config
        .projects
        .iter()
        .any(|project| project.maven_id.as_deref() == Some(id))
    {
        return Err(Error::Invalid(
            "Cannot remove a Maven bound to a project".into(),
        ));
    }
    // Quarantine managed files first so a failed config commit can be rolled back
    // instead of leaving a record that points at deleted files.
    let mut quarantined = None;
    if install.source == MavenSource::Managed && fs::symlink_metadata(&install.path).is_ok() {
        let root = mavens_dir(store)?;
        real_child_of(&install.path, &root)?;
        let trash = root.join(format!(".jdeck-trash-{}", unique_id()));
        fs::rename(&install.path, &trash)?;
        quarantined = Some(trash);
    }
    if let Err(error) = store.update(|config| {
        config.mavens.retain(|maven| maven.id != id);
        Ok(())
    }) {
        if let Some(trash) = &quarantined {
            fs::rename(trash, &install.path)?;
        }
        return Err(error);
    }
    if let Some(trash) = quarantined {
        safe_remove_tree(&trash)?;
    }
    Ok(())
}

/// Atomically switch the globally active Maven after a health check.
pub fn activate_maven(store: &ConfigStore, id: &str) -> Result<Config> {
    let _lock = crate::shims::operation_lock(store)?;
    let config = store.load()?;
    let install = config
        .mavens
        .iter()
        .find(|maven| maven.id == id)
        .ok_or_else(|| Error::Invalid("Unknown Maven".into()))?;
    healthy_maven(&install.path)?;
    store.update(|config| {
        config.active_maven_id = Some(id.to_string());
        Ok(())
    })
}

// ---------------------------------------------------------------------------
// Maven cache governance (v0.5.0 / M16)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MavenStaleReport {
    pub repository: PathBuf,
    pub file_count: u64,
    pub total_bytes: u64,
    pub sample_paths: Vec<String>,
}

fn is_stale_maven_file(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    name.ends_with(".lastUpdated") || name == "_remote.repositories"
}

fn collect_stale_maven_files(root: &Path) -> Result<(Vec<(PathBuf, u64)>, u64)> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(name: &str) -> (PathBuf, ConfigStore, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "jdeck-maven-{name}-{}-{}",
            std::process::id(),
            unique_id()
        ));
        let home = root.join("jdeck-home");
        let profile = root.join("profile");
        let store = ConfigStore::new(home.clone());
        store.initialize().unwrap();
        (root, store, profile)
    }

    fn settings(profile: &Path) -> PathBuf {
        profile.join(".m2").join("settings.xml")
    }

    #[test]
    fn parses_mirrors_repository_and_recognizes_presets() {
        let (root, _, profile) = workspace("inspect");
        let path = settings(&profile);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, format!(r#"<settings><localRepository>{}</localRepository><mirrors><mirror><id>ali</id><name>Aliyun</name><url>https://maven.aliyun.com/repository/central</url><mirrorOf>central</mirrorOf></mirror></mirrors></settings>"#, encode_xml(&root.join("repo").to_string_lossy()))).unwrap();
        let status = inspect_maven_with_path(&profile, None).unwrap();
        assert_eq!(status.preset, MirrorPreset::Aliyun);
        assert_eq!(status.local_repository, root.join("repo"));
        assert_eq!(status.mirrors[0].name.as_deref(), Some("Aliyun"));
        assert_eq!(status.local_repository_size, Some(0));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn updates_only_managed_mirror_and_local_repository() {
        let (root, store, profile) = workspace("preserve");
        let path = settings(&profile);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let original = r#"<?xml version="1.0"?>
<settings>
  <servers><server><id>private</id><username>user &amp; team</username></server></servers>
  <profiles><profile><id>release</id></profile></profiles>
  <proxies><proxy><id>proxy</id></proxy></proxies>
  <mirrors><mirror><id>other</id><url>https://example.invalid/other</url><mirrorOf>other</mirrorOf></mirror></mirrors>
</settings>"#;
        fs::write(&path, original).unwrap();
        let repository = root.join("repository with & symbols");
        let status = update_maven_settings(
            &store,
            &profile,
            Some(MirrorPreset::Aliyun),
            Some(repository.clone()),
        )
        .unwrap();
        let updated = fs::read_to_string(&path).unwrap();
        for preserved in ["<servers><server><id>private</id><username>user &amp; team</username></server></servers>", "<profiles><profile><id>release</id></profile></profiles>", "<proxies><proxy><id>proxy</id></proxy></proxies>", "<id>other</id>"] {
            assert!(updated.contains(preserved), "missing preserved XML: {preserved}");
        }
        assert!(updated.contains(MANAGED_BEGIN));
        assert!(updated.contains("repository with &amp; symbols"));
        assert_eq!(status.local_repository, repository);
        let first = list_maven_backups(&store).unwrap();
        assert_eq!(first.len(), 1);

        let status =
            update_maven_settings(&store, &profile, Some(MirrorPreset::Tencent), None).unwrap();
        assert_eq!(status.preset, MirrorPreset::Tencent);
        let switched = fs::read_to_string(&path).unwrap();
        assert_eq!(switched.matches(MANAGED_BEGIN).count(), 1);
        assert!(!switched.contains("jdeck-aliyun"));
        assert!(switched.contains("<id>other</id>"));

        let official =
            update_maven_settings(&store, &profile, Some(MirrorPreset::Official), None).unwrap();
        assert_eq!(official.preset, MirrorPreset::Official);
        let official_xml = fs::read_to_string(&path).unwrap();
        assert!(!official_xml.contains(MANAGED_BEGIN));
        assert!(official_xml.contains("<id>other</id>"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn idempotent_update_does_not_create_a_backup() {
        let (root, store, profile) = workspace("idempotent");
        update_maven_settings(
            &store,
            &profile,
            Some(MirrorPreset::Huawei),
            Some(root.join("repo")),
        )
        .unwrap();
        let before = fs::read(settings(&profile)).unwrap();
        update_maven_settings(
            &store,
            &profile,
            Some(MirrorPreset::Huawei),
            Some(root.join("repo")),
        )
        .unwrap();
        assert_eq!(fs::read(settings(&profile)).unwrap(), before);
        assert_eq!(list_maven_backups(&store).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn restore_uses_compare_before_restore_and_supports_originally_absent_file() {
        let (root, store, profile) = workspace("restore");
        let original = "<settings><servers><server><id>keep</id></server></servers></settings>";
        fs::create_dir_all(settings(&profile).parent().unwrap()).unwrap();
        fs::write(settings(&profile), original).unwrap();
        update_maven_settings(&store, &profile, Some(MirrorPreset::Aliyun), None).unwrap();
        let backup = list_maven_backups(&store).unwrap().remove(0);
        restore_maven_backup(&store, &profile, &backup.id).unwrap();
        assert_eq!(fs::read_to_string(settings(&profile)).unwrap(), original);

        fs::write(settings(&profile), "<settings>user edit</settings>").unwrap();
        let error = restore_maven_backup(&store, &profile, &backup.id)
            .unwrap_err()
            .to_string();
        assert!(error.contains("后续编辑"));
        assert_eq!(
            fs::read_to_string(settings(&profile)).unwrap(),
            "<settings>user edit</settings>"
        );

        let (absent_root, absent_store, absent_profile) = workspace("restore-absent");
        update_maven_settings(
            &absent_store,
            &absent_profile,
            Some(MirrorPreset::Aliyun),
            None,
        )
        .unwrap();
        let absent = list_maven_backups(&absent_store).unwrap().remove(0);
        restore_maven_backup(&absent_store, &absent_profile, &absent.id).unwrap();
        assert!(!settings(&absent_profile).exists());
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(absent_root).unwrap();
    }

    #[test]
    fn rejects_invalid_input_and_broken_managed_markers() {
        let (root, store, profile) = workspace("invalid");
        assert!(
            update_maven_settings(&store, &profile, None, Some(PathBuf::from("relative"))).is_err()
        );
        assert!(update_maven_settings(&store, &profile, Some(MirrorPreset::Custom), None).is_err());
        fs::create_dir_all(settings(&profile).parent().unwrap()).unwrap();
        fs::write(
            settings(&profile),
            format!("<settings><mirrors>{MANAGED_BEGIN}</mirrors></settings>"),
        )
        .unwrap();
        assert!(update_maven_settings(&store, &profile, Some(MirrorPreset::Aliyun), None).is_err());
        assert!(list_maven_backups(&store).unwrap().is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn parser_handles_comments_cdata_and_namespace_prefixes() {
        let source = r#"<?xml version="1.0"?><s:settings xmlns:s="urn:test"><!-- <mirror> --><s:mirrors><s:mirror><s:id>x</s:id><s:url><![CDATA[https://example.invalid/?a=1&b=2]]></s:url><s:mirrorOf>central</s:mirrorOf></s:mirror></s:mirrors></s:settings>"#;
        let elements = parse_xml(source).unwrap();
        let settings = root_settings(&elements).unwrap();
        let mirrors = direct_children(&elements, settings, "mirrors");
        let mirror = direct_child(&elements, mirrors[0], "mirror").unwrap();
        let parsed = parse_mirror(source, mirror, &elements).unwrap();
        assert_eq!(parsed.id, "x");
        assert_eq!(parsed.mirror_of, "central");
        assert!(updated_namespace_preservation(source));
    }

    #[test]
    fn aliyun_preset_uses_the_public_repository() {
        let updated = update_mirror("<settings/>", MirrorPreset::Aliyun).unwrap();
        assert!(updated.contains("https://maven.aliyun.com/repository/public"));
        assert_eq!(
            MirrorPreset::from_url("https://maven.aliyun.com/repository/public"),
            MirrorPreset::Aliyun
        );
    }

    #[test]
    fn self_closing_mirrors_element_is_expanded_so_the_mirror_stays_inside() {
        let updated =
            update_mirror("<settings><mirrors/></settings>", MirrorPreset::Aliyun).unwrap();
        let elements = parse_xml(&updated).unwrap();
        let settings = root_settings(&elements).unwrap();
        let mirrors = direct_children(&elements, settings, "mirrors");
        assert_eq!(mirrors.len(), 1);
        assert!(direct_child(&elements, mirrors[0], "mirror").is_some());
        let status_mirrors: Vec<_> = elements
            .iter()
            .filter(|e| e.name == "mirror" && contained_in_settings(e, settings, &elements))
            .collect();
        assert_eq!(status_mirrors.len(), 1);
        // Switching again keeps exactly one managed block.
        let again = update_mirror(&updated, MirrorPreset::Tencent).unwrap();
        assert_eq!(again.matches(MANAGED_BEGIN).count(), 1);
        assert!(again.contains("jdeck-tencent"));
    }

    #[test]
    fn removing_a_managed_maven_with_missing_files_still_drops_the_record() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let root = mavens_dir(&store).unwrap();
        fs::create_dir_all(&root).unwrap();
        let source = fake_maven(&root.join(".jdeck-staging"), "3.8.8");
        let install =
            commit_maven_install(&store, "3.8.8", &source, &root, &AtomicBool::new(false)).unwrap();
        fs::remove_dir_all(&install.path).unwrap();
        remove_maven(&store, &install.id).unwrap();
        assert!(store.load().unwrap().mavens.is_empty());
    }

    #[test]
    fn expands_a_self_closing_settings_root_before_inserting() {
        let updated = update_local_repository("<settings/>", Path::new("/tmp/repository")).unwrap();
        assert!(updated.contains("<settings>"));
        assert!(updated.contains("<localRepository>/tmp/repository</localRepository>"));
        assert!(updated.contains("</settings>"));
        let updated = update_mirror("<settings />", MirrorPreset::Aliyun).unwrap();
        assert!(updated.contains(MANAGED_BEGIN));
        assert_eq!(
            parse_xml(&updated)
                .unwrap()
                .iter()
                .filter(|e| e.name == "settings")
                .count(),
            1
        );
    }

    fn updated_namespace_preservation(source: &str) -> bool {
        let updated = update_mirror(source, MirrorPreset::Aliyun).unwrap();
        updated.contains("<s:mirrors>") && updated.contains("xmlns:s=\"urn:test\"")
    }

    fn fake_maven(root: &Path, version: &str) -> PathBuf {
        let path = root.join(format!("apache-maven-{version}"));
        fs::create_dir_all(path.join("bin")).unwrap();
        fs::create_dir_all(path.join("lib")).unwrap();
        fs::write(path.join("bin").join("mvn"), "#!/bin/sh\n").unwrap();
        #[cfg(target_os = "windows")]
        fs::write(path.join("bin").join("mvn.cmd"), "@echo off\r\n").unwrap();
        fs::write(
            path.join("lib").join(format!("maven-core-{version}.jar")),
            b"jar",
        )
        .unwrap();
        path
    }

    #[test]
    fn maven_core_version_is_parsed_from_the_exact_jar_name() {
        let temp = tempfile::tempdir().unwrap();
        let path = fake_maven(temp.path(), "3.9.9");
        assert_eq!(parse_maven_core_version(&path).unwrap(), "3.9.9");
        fs::write(path.join("lib").join("maven-core-3.8.8.jar"), b"jar").unwrap();
        assert!(parse_maven_core_version(&path).is_err());
        fs::remove_file(path.join("lib").join("maven-core-3.8.8.jar")).unwrap();
        fs::remove_file(path.join("lib").join("maven-core-3.9.9.jar")).unwrap();
        assert!(parse_maven_core_version(&path).is_err());
    }

    #[test]
    fn importing_the_same_directory_is_idempotent() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().to_path_buf());
        store.initialize().unwrap();
        let path = fake_maven(temp.path(), "3.6.3");
        let first = import_maven(&store, &path).unwrap();
        let second = import_maven(&store, &path).unwrap();
        assert_eq!(first.id, second.id);
        assert_eq!(store.load().unwrap().mavens.len(), 1);
        assert!(activate_maven(&store, &first.id).is_ok());
        assert_eq!(active_maven(&store).unwrap().unwrap().id, first.id);
        // Activated and imported entries are protected from deletion.
        assert!(remove_maven(&store, &first.id).is_err());
    }

    #[test]
    fn removal_protects_project_bindings_and_managed_directories() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().to_path_buf());
        store.initialize().unwrap();
        let managed = mavens_dir(&store).unwrap();
        let path = fake_maven(&managed, "3.9.8");
        let install = import_maven(&store, &path).unwrap();
        store
            .update(|config| {
                config.projects.push(crate::model::Project {
                    path: temp.path().join("repo"),
                    jdk_id: "unused".into(),
                    maven_id: Some(install.id.clone()),
                    gradle_id: None,
                });
                Ok(())
            })
            .expect_err("unknown JDK binding must be rejected");
        // Bind through a valid JDK so validation accepts the Maven binding.
        store
            .update(|config| {
                config.jdks.push(crate::model::Jdk {
                    id: "jdk".into(),
                    name: "JDK".into(),
                    version: "21".into(),
                    major_version: 21,
                    vendor: "test".into(),
                    arch: "x86_64".into(),
                    path: temp.path().join("jdk"),
                    source: crate::model::JdkSource::Managed,
                    size_bytes: 0,
                });
                config.projects.push(crate::model::Project {
                    path: temp.path().join("repo"),
                    jdk_id: "jdk".into(),
                    maven_id: Some(install.id.clone()),
                    gradle_id: None,
                });
                Ok(())
            })
            .unwrap();
        assert!(remove_maven(&store, &install.id).is_err());
        store
            .update(|config| {
                config.projects.clear();
                Ok(())
            })
            .unwrap();
        remove_maven(&store, &install.id).unwrap();
        assert!(path.exists(), "imported entries keep the original files");
        assert!(store.load().unwrap().mavens.is_empty());

        // A managed entry inside <JDECK_HOME>/mavens is deleted on removal.
        let managed_path = fake_maven(&managed, "3.9.9");
        store
            .update(|config| {
                config.mavens.push(MavenInstall {
                    id: "maven-3.9.9".into(),
                    name: "Apache Maven 3.9.9".into(),
                    version: "3.9.9".into(),
                    path: managed_path.clone(),
                    source: MavenSource::Managed,
                    size_bytes: 0,
                });
                Ok(())
            })
            .unwrap();
        remove_maven(&store, "maven-3.9.9").unwrap();
        assert!(
            !managed_path.exists(),
            "managed files are deleted on removal"
        );
    }

    #[test]
    fn catalog_and_checksum_sidecars_are_well_formed() {
        let catalog = maven_catalog();
        assert_eq!(catalog.len(), 4);
        for entry in catalog {
            assert!(entry.version.starts_with("3."));
            assert!(entry
                .official_url
                .starts_with("https://archive.apache.org/"));
            assert!(entry.mirror_url.starts_with("https://"));
            assert_eq!(entry.checksum_url, format!("{}.sha512", entry.official_url));
            assert_eq!(
                entry.mirror_checksum_url,
                format!("{}.sha512", entry.mirror_url)
            );
            assert!(entry.archive.contains(&entry.version));
        }
        assert_eq!(parse_checksum("abc  apache-maven-3.9.9-bin.tar.gz\n"), None);
        let digest = "a".repeat(128);
        assert_eq!(
            parse_checksum(&format!("{digest}  archive.tar.gz")),
            Some(digest)
        );
    }

    #[test]
    fn commit_maven_install_places_managed_maven_in_root() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("jdeck"));
        store.initialize().unwrap();
        let root = mavens_dir(&store).unwrap();
        fs::create_dir_all(&root).unwrap();
        let staging = root.join(".jdeck-staging");
        fs::create_dir_all(&staging).unwrap();
        let source = fake_maven(&staging, "3.9.9");
        let cancel = AtomicBool::new(false);
        let install = commit_maven_install(&store, "3.9.9", &source, &root, &cancel).unwrap();
        assert_eq!(install.id, "maven-3.9.9");
        assert_eq!(install.source, MavenSource::Managed);
        assert!(install.path.is_dir());
        assert_eq!(store.load().unwrap().mavens.len(), 1);
        // Re-installing the same version is rejected cleanly.
        let dup = fake_maven(&staging, "3.9.9");
        assert!(commit_maven_install(&store, "3.9.9", &dup, &root, &cancel).is_err());
    }

    #[test]
    fn stale_maven_cache_cleanup_removes_only_metadata_and_keeps_artifacts() {
        let temp = tempfile::tempdir().unwrap();
        let repo = temp.path().join(".m2/repository/org/example/lib/1.0");
        fs::create_dir_all(&repo).unwrap();
        let jar = repo.join("lib-1.0.jar");
        let pom = repo.join("lib-1.0.pom");
        let stale1 = repo.join("lib-1.0.jar.lastUpdated");
        let stale2 = repo.join("_remote.repositories");
        fs::write(&jar, b"jar-bytes").unwrap();
        fs::write(&pom, b"pom-bytes").unwrap();
        fs::write(&stale1, b"stale").unwrap();
        fs::write(&stale2, b"remote").unwrap();

        let report = scan_maven_stale_files(temp.path()).unwrap();
        assert_eq!(report.file_count, 2);
        assert_eq!(report.total_bytes, 11);
        let cleaned = clean_maven_stale_files(temp.path()).unwrap();
        assert_eq!(cleaned.file_count, 2);
        assert!(jar.is_file());
        assert!(pom.is_file());
        assert!(!stale1.exists());
        assert!(!stale2.exists());
    }
}
