//! Read-only diagnosis. Fixes reuse the backed-up, user-scoped M2 transactions.
use crate::{
    config::ConfigStore,
    environment::{self, EnvironmentState},
    model::{platform_path_key, Config},
    Error, Result,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Passed,
    Warning,
    Error,
}
#[derive(Debug, Serialize)]
pub struct Check {
    pub id: String,
    pub status: Status,
    pub title: String,
    pub detail: String,
    pub can_fix: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail_key: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
}
#[derive(Debug, Serialize)]
pub struct Report {
    pub score: u32,
    pub checks: Vec<Check>,
    pub backups: Vec<PathBuf>,
}
pub fn report_to_pretty_json(report: &Report) -> Result<String> {
    Ok(serde_json::to_string_pretty(report)?)
}
fn check(id: &str, okay: bool, severe: bool, title: &str, detail: String, can_fix: bool) -> Check {
    Check {
        id: id.into(),
        status: if okay {
            Status::Passed
        } else if severe {
            Status::Error
        } else {
            Status::Warning
        },
        title: title.into(),
        detail,
        can_fix: !okay && can_fix,
        title_key: Some(format!("doctor.check.{id}.title")),
        detail_key: None,
        params: BTreeMap::new(),
    }
}
fn check_i18n(
    mut item: Check,
    detail_key: impl Into<String>,
    params: Vec<(&str, String)>,
) -> Check {
    item.detail_key = Some(detail_key.into());
    for (k, v) in params {
        item.params.insert(k.into(), v);
    }
    item
}
fn same_path(a: &Path, b: &Path) -> bool {
    platform_path_key(a).trim_end_matches(['/', '\\'])
        == platform_path_key(b).trim_end_matches(['/', '\\'])
}
fn resolved(entries: &[PathBuf], name: &str) -> Option<PathBuf> {
    entries
        .iter()
        .map(|directory| directory.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
        .find(|path| path.is_file())
        .map(|path| path.canonicalize().unwrap_or(path))
}
pub fn diagnose(store: &ConfigStore, profile: &Path) -> Result<Report> {
    let config = store.load()?;
    let shims = store.home().join("shims");
    let mut checks = vec![];
    let missing: Vec<_> = crate::selection::SHIM_TOOLS
        .iter()
        .filter(|name| {
            !shims
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
                .is_file()
        })
        .copied()
        .collect();
    checks.push(check_i18n(
        check(
            "shims",
            missing.is_empty(),
            true,
            "Java 启动器",
            if missing.is_empty() {
                "全部 Java 启动器已部署".into()
            } else {
                format!("缺少：{}", missing.join(", "))
            },
            true,
        ),
        if missing.is_empty() {
            "doctor.check.shims.ok"
        } else {
            "doctor.check.shims.missing"
        },
        vec![("missing", missing.join(", "))],
    ));
    match environment::snapshot(profile) {
        Ok(state) => inspect_persisted(&state, &shims, &mut checks),
        Err(error) => checks.push(check(
            "user-path",
            false,
            true,
            "用户环境读取",
            format!("{error}。请在当前用户的常规桌面会话中重新检测。"),
            false,
        )),
    }
    let entries: Vec<_> =
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    inspect_process(&entries, &shims, &mut checks);
    #[cfg(target_os = "windows")]
    {
        let cmd = crate::terminal::cmd_autorun::detect(store)
            .unwrap_or_else(|_| crate::terminal::cmd_autorun::detect_global_for_doctor());
        inspect_machine_path_conflicts(&cmd, &mut checks);
    }
    let current = store.home().join("current");
    let target = config
        .jdks
        .iter()
        .find(|jdk| Some(&jdk.id) == config.global_jdk_id.as_ref());
    let valid = target.is_some_and(|jdk| {
        current
            .canonicalize()
            .ok()
            .zip(jdk.path.canonicalize().ok())
            .is_some_and(|(a, b)| same_path(&a, &b))
    });
    checks.push(check(
        "current",
        valid,
        target.is_some(),
        "全局 Java 与固定路径",
        target
            .map(|jdk| {
                format!(
                    "当前选择：{}；固定路径：{}{}",
                    jdk.name,
                    current.display(),
                    if valid {
                        ""
                    } else {
                        "（尚未正确指向所选 JDK）"
                    }
                )
            })
            .unwrap_or_else(|| "请先在已安装页面选择一个 JDK".into()),
        target.is_some(),
    ));
    if let Some(warning) = &config.current_link_warning {
        if let Some(check) = checks.iter_mut().find(|check| check.id == "current") {
            check.detail.push_str("。 ");
            check.detail.push_str(warning);
        }
    }
    let tools = [
        crate::desktop::curl_executable(),
        crate::desktop::tar_executable(),
    ];
    checks.push(check(
        "download-tools",
        tools.iter().all(|p| p.is_file()),
        true,
        "系统下载与解压工具",
        tools
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("；"),
        false,
    ));
    let mvn = resolved(&entries, "mvn");
    let mvn_hit = mvn
        .as_ref()
        .is_some_and(|p| p.parent().is_some_and(|parent| same_path(parent, &shims)));
    checks.push(check_i18n(
        check(
            "mvn-shim",
            mvn_hit,
            false,
            "Maven 启动器命中",
            mvn.as_ref()
                .map(|p| format!("mvn：{}", p.display()))
                .unwrap_or_else(|| {
                    "PATH 中未找到 mvn；启用 Maven 版本后将自动通过 JDeck shims 提供。".into()
                }),
            false,
        ),
        if mvn.is_some() {
            "doctor.check.mvn-shim.found"
        } else {
            "doctor.check.mvn-shim.missing"
        },
        vec![(
            "path",
            mvn.as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        )],
    ));
    let gradle = resolved(&entries, "gradle");
    let gradle_hit = gradle
        .as_ref()
        .is_some_and(|p| p.parent().is_some_and(|parent| same_path(parent, &shims)));
    checks.push(check_i18n(
        check(
            "gradle-shim",
            gradle_hit,
            false,
            "Gradle 启动器命中",
            gradle
                .as_ref()
                .map(|p| format!("gradle：{}", p.display()))
                .unwrap_or_else(|| {
                    "PATH 中未找到 gradle；启用 Gradle 版本后将自动通过 JDeck shims 提供。".into()
                }),
            false,
        ),
        if gradle.is_some() {
            "doctor.check.gradle-shim.found"
        } else {
            "doctor.check.gradle-shim.missing"
        },
        vec![(
            "path",
            gradle
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        )],
    ));
    let mut bad_jdeck = Vec::new();
    for project in &config.projects {
        let local = project.path.join(".jdeck.json");
        if local.is_file() {
            if let Err(error) = crate::projects::inspect_project(&project.path) {
                bad_jdeck.push(format!("{} ({error})", local.display()));
            }
        }
    }
    checks.push(check_i18n(
        check(
            "project-jdeck-json",
            bad_jdeck.is_empty(),
            false,
            "项目 .jdeck.json 校验",
            if bad_jdeck.is_empty() {
                "已绑定项目的 .jdeck.json 均为有效配置".into()
            } else {
                format!(
                    "以下 .jdeck.json 存在格式或字段冲突：{}",
                    bad_jdeck.join("；")
                )
            },
            false,
        ),
        if bad_jdeck.is_empty() {
            "doctor.check.project-jdeck-json.ok"
        } else {
            "doctor.check.project-jdeck-json.bad"
        },
        vec![("errors", bad_jdeck.join("；"))],
    ));
    let score = if checks.is_empty() {
        100
    } else {
        checks
            .iter()
            .map(|c| match c.status {
                Status::Passed => 100,
                Status::Warning => 50,
                Status::Error => 0,
            })
            .sum::<u32>()
            / checks.len() as u32
    };
    Ok(Report {
        score,
        checks,
        backups: environment::backups(store)?,
    })
}
fn inspect_persisted(state: &EnvironmentState, shims: &Path, checks: &mut Vec<Check>) {
    match state {
        EnvironmentState::Windows { path, .. } => {
            let text = path
                .as_ref()
                .and_then(|v| v.text().ok())
                .unwrap_or_default();
            let first = text.split(';').next().unwrap_or("").trim_matches('"');
            checks.push(check_i18n(
                check("user-path", same_path(Path::new(first), shims), true, "用户 PATH 优先级", format!("用户 PATH 首项：{}。自动修复只调整 HKCU 用户变量；机器级 PATH 的冲突需手动处理。", if first.is_empty() { "未配置" } else { first }), true),
                "doctor.check.user-path.windows",
                vec![("first", if first.is_empty() { "—".into() } else { first.into() })],
            ));
        }
        EnvironmentState::Macos { files } => {
            let marker = "# >>> JDeck initialize >>>";
            let expected =
                crate::environment::edit_shell_block("", shims.parent(), false).unwrap_or_default();
            let path_line = expected
                .lines()
                .find(|line| line.starts_with("export PATH="));
            let ready = files.iter().all(|file| {
                let text = String::from_utf8_lossy(file.contents.as_deref().unwrap_or_default());
                text.contains(marker)
                    && path_line.is_some_and(|line| text.lines().any(|value| value == line))
            });
            checks.push(check_i18n(
                check("user-path", ready, true, "Shell 初始化", "检查 .zshrc / .bash_profile 中带标记的 JDeck PATH 块；首次配置后需新开 Shell 或手动 source 一次。".into(), true),
                "doctor.check.user-path.unix",
                vec![],
            ));
            let mut conflicts = vec![];
            for file in files {
                let text = String::from_utf8_lossy(file.contents.as_deref().unwrap_or_default());
                let mut owned = false;
                for (index, line) in text.lines().enumerate() {
                    let line = line.trim();
                    if line == marker {
                        owned = true;
                    }
                    if !owned
                        && !line.starts_with('#')
                        && (line.starts_with("export JAVA_HOME=") || line.starts_with("JAVA_HOME="))
                    {
                        conflicts.push(format!("{}:{}", file.path.display(), index + 1));
                    }
                    if line == "# <<< JDeck initialize <<<" {
                        owned = false;
                    }
                }
            }
            checks.push(check_i18n(
                check("shell-java-home", conflicts.is_empty(), false, "Shell 中的 JAVA_HOME", if conflicts.is_empty() { "未发现 JDeck 块之外的硬编码赋值".into() } else { format!("请备份后检查以下赋值，并将 JAVA_HOME 指向 JDeck current：{}。JDeck 不会自动删除用户的 Shell 指令。", conflicts.join("；")) }, false),
                if conflicts.is_empty() { "doctor.check.shell-java-home.ok" } else { "doctor.check.shell-java-home.conflict" },
                vec![("list", conflicts.join("；"))],
            ));
        }
    }
}
fn inspect_process(entries: &[PathBuf], shims: &Path, checks: &mut Vec<Check>) {
    checks.push(check_i18n(
        check("process-path", entries.first().is_some_and(|entry| same_path(entry, shims)), false, "当前进程 PATH", "此项反映 JDeck 启动时继承的 PATH。首次配置后需重开终端和 JDeck 一次；之后切换 JDK 无需重启终端。若系统级 PATH 中 Java 排在用户 PATH 前，请手动调整系统项。".into(), false),
        "doctor.check.process-path.detail",
        vec![],
    ));
    let java = resolved(entries, "java");
    let javac = resolved(entries, "javac");
    let consistent = java
        .as_ref()
        .zip(javac.as_ref())
        .is_some_and(|(a, b)| same_path(a.parent().unwrap(), b.parent().unwrap()));
    let java_str = java
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "未找到".into());
    let javac_str = javac
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "未找到".into());
    checks.push(check_i18n(
        check(
            "java-javac",
            consistent,
            true,
            "java / javac 来源",
            format!(
                "java：{java_str}；javac：{javac_str}。不同目录时请将 JDeck shims 置于两者之前。"
            ),
            false,
        ),
        "doctor.check.java-javac.detail",
        vec![("java", java_str), ("javac", javac_str)],
    ));
    let mut seen = std::collections::HashSet::new();
    let java_dirs: Vec<_> = entries
        .iter()
        .filter(|entry| seen.insert(platform_path_key(entry)))
        .filter(|entry| {
            entry
                .join(format!("java{}", std::env::consts::EXE_SUFFIX))
                .is_file()
        })
        .collect();
    let dir_list = java_dirs
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join("；");
    checks.push(check_i18n(
        check(
            "multiple-java",
            java_dirs.len() <= 1,
            false,
            "多个 Java 路径",
            if java_dirs.len() <= 1 {
                "PATH 未发现多个 Java 目录".into()
            } else {
                format!("以下目录均包含 Java，请保留所需路径并确认优先级：{dir_list}")
            },
            false,
        ),
        if java_dirs.len() <= 1 {
            "doctor.check.multiple-java.ok"
        } else {
            "doctor.check.multiple-java.many"
        },
        vec![("dirs", dir_list)],
    ));
    #[cfg(target_os = "windows")]
    {
        let shim_pos = entries.iter().position(|p| same_path(p, shims));
        let oracle = entries.iter().position(|p| {
            let value = p.to_string_lossy().replace('/', "\\").to_lowercase();
            value.contains("\\oracle\\java\\javapath")
        });
        let conflict = oracle.is_some_and(|position| shim_pos.is_none_or(|shim| position < shim));
        checks.push(check_i18n(
            check("oracle-javapath", !conflict, false, "Oracle javapath 抢占", "若 Oracle\\Java\\javapath 位于 JDeck shims 之前，请在 Windows 环境变量面板手动降低其优先级；自动修复不更改系统级 PATH。".into(), false),
            "doctor.check.oracle-javapath.detail",
            vec![],
        ));
    }
}

#[cfg(target_os = "windows")]
fn inspect_machine_path_conflicts(
    cmd: &crate::terminal::cmd_autorun::CmdStatus,
    checks: &mut Vec<Check>,
) {
    if !cmd.machine_path_conflicts.is_empty() {
        let list = cmd.machine_path_conflicts.join("；");
        let detail = if cmd.cmd_autorun_installed {
            format!("系统级 Machine PATH 中的 Java 目录：{list}。当前 JDeck 目录已接入普通 CMD，新开 CMD 会实时跟随切换；PowerShell 可在「终端接入」中单独启用，Git Bash / IDE 仍可能命中这些目录。需彻底根治时，请备份后以管理员身份编辑系统环境变量 Path，仅删除确认的 JDK 冲突项，并重启相关程序。")
        } else if let Some(other) = &cmd.cmd_autorun_other_profile {
            format!("系统级 Machine PATH 中的 Java 目录：{list}。检测到 CMD AutoRun 指向其他/旧的 JDeck 目录（{other}），当前 JDeck 的切换不会在普通 CMD 中生效。免管理员处理：到「已安装」页点击「更新为当前 JDeck 目录」；PowerShell 可在「终端接入」单独启用。Git Bash / IDE 若要根治，请备份后以管理员身份编辑系统环境变量 Path，仅删除确认的 JDK 冲突项。")
        } else {
            format!("系统级 Machine PATH 中的 Java 目录：{list}。它们位于所有用户 PATH 之前，导致新开的普通 CMD 直接命中旧 JDK。免管理员处理：到「已安装」页的「终端接入」分别启用 CMD 与 PowerShell，JDeck 会在进程启动时把 shims 前置，切换即时生效。Git Bash / IDE 若要根治，请备份后以管理员身份编辑系统环境变量 Path，仅删除确认的 JDK 冲突项。")
        };
        checks.push(check(
            "machine-path",
            false,
            false,
            "系统级 PATH 抢占",
            detail,
            false,
        ));
    } else {
        checks.push(check(
            "machine-path",
            true,
            false,
            "系统级 PATH 抢占",
            "Machine PATH 中未发现硬编码的 JDK bin / jre\\bin / Oracle javapath 目录。".into(),
            false,
        ));
    }
}

#[cfg(windows)]
pub fn machine_path_conflicts() -> Vec<String> {
    crate::terminal::cmd_autorun::detect_global_for_doctor().machine_path_conflicts
}

#[cfg(not(windows))]
pub fn machine_path_conflicts() -> Vec<String> {
    vec![]
}
pub fn fix(store: &ConfigStore, profile: &Path, shim: &Path, id: &str) -> Result<Config> {
    match id {
        "shims" => {
            crate::shims::deploy(store, shim)?;
        }
        "user-path" => {
            crate::shims::deploy(store, shim)?;
            let receipt = crate::shims::install_environment(store, profile)?;
            store.update(|config| {
                if let Some(path) = receipt.backup_path {
                    config.last_environment_backup = Some(path);
                }
                Ok(())
            })?;
        }
        "current" => {
            let config = store.load()?;
            let id = config
                .global_jdk_id
                .ok_or_else(|| Error::Invalid("Select a JDK first".into()))?;
            let receipt = crate::shims::activate(store, &id, profile)?;
            store.update(|config| {
                if let Some(path) = receipt.environment_backup {
                    config.last_environment_backup = Some(path);
                }
                Ok(())
            })?;
        }
        _ => {
            return Err(Error::Invalid(
                "This finding requires the manual guidance shown in Doctor".into(),
            ))
        }
    }
    store.load()
}
pub fn restore(store: &ConfigStore, backup: &Path) -> Result<Config> {
    environment::restore(store, backup)?;
    store.update(|config| {
        config.sync_system_java_home = false;
        config.last_environment_backup = None;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[test]
    fn distinguishes_java_and_javac_and_never_fixes_unknown_ids() {
        let temp = tempfile::tempdir().unwrap();
        let a = temp.path().join("a");
        let b = temp.path().join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        fs::write(
            a.join(format!("java{}", std::env::consts::EXE_SUFFIX)),
            "java",
        )
        .unwrap();
        fs::write(
            b.join(format!("javac{}", std::env::consts::EXE_SUFFIX)),
            "javac",
        )
        .unwrap();
        let mut checks = vec![];
        inspect_process(&[a.clone(), b], &a, &mut checks);
        assert!(checks
            .iter()
            .any(|c| c.id == "java-javac" && matches!(c.status, Status::Error)));
        let store = ConfigStore::new(temp.path().join("profile"));
        store.initialize().unwrap();
        assert!(fix(&store, temp.path(), Path::new("unused"), "oracle-javapath").is_err());
    }
    #[test]
    fn mac_shell_diagnosis_detects_external_java_home() {
        let shims = Path::new("/Users/user/.jdeck/shims");
        let mut checks = vec![];
        let text = format!(
            "export JAVA_HOME=/old/jdk\n{}",
            crate::environment::edit_shell_block("", shims.parent(), true).unwrap()
        );
        let state = EnvironmentState::Macos {
            files: vec![environment::ShellFile {
                path: "/Users/user/.zshrc".into(),
                contents: Some(text.into_bytes()),
                unix_mode: None,
            }],
        };
        inspect_persisted(&state, shims, &mut checks);
        assert!(checks
            .iter()
            .any(|c| c.id == "user-path" && matches!(c.status, Status::Passed)));
        assert!(checks.iter().any(|c| c.id == "shell-java-home"
            && matches!(c.status, Status::Warning)
            && !c.can_fix));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn machine_path_doctor_distinguishes_stale_profile_from_connected_current_profile() {
        let mut checks = vec![];
        inspect_machine_path_conflicts(
            &crate::terminal::cmd_autorun::CmdStatus {
                machine_path_conflicts: vec![r"D:\software_env\jdk21\bin".into()],
                user_path_has_shims: false,
                cmd_autorun_installed: false,
                cmd_autorun_other_profile: Some(r"C:\old-jdeck".into()),
            },
            &mut checks,
        );
        let item = checks.iter().find(|c| c.id == "machine-path").unwrap();
        assert!(matches!(item.status, Status::Warning));
        assert!(item.detail.contains(r"C:\old-jdeck"));
        assert!(item.detail.contains("更新为当前 JDeck 目录"));
    }
}
