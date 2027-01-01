# 更新日志 / Changelog

JDeck 的全部版本演进。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

本文件记录产品能力与安全边界的变化；逐阶段的真实验证命令、退出码、失败与修复过程见 [`plan/PROGRESS.md`](plan/PROGRESS.md)，不在本文件重复。

---

## [2.6.0] - 2027-01-01

> 二十项功能迭代（`M80` → `M85`）：CLI `projects show` / `status --compact` / `jdk|maven|gradle path` / `env --json` / `doctor --summary` / `mirror --json`、Installed 来源/LTS 筛选与复制 `use`、Maven/Gradle 搜索排序与复制命令、Download 架构筛选与计数、Projects 构建系统/无标签筛选与复制项目矩阵、Doctor 可修复筛选与 CLI 清单、Processes 内存阈值筛选与线程头过滤、Settings 复制 `config.json` 路径与命令面板补齐。

详见 [`plan/V2_6_PLAN.md`](plan/V2_6_PLAN.md)。

---

## [2.5.0] - 2027-01-01

> 十六项闭环功能迭代（`M75` → `M79`）：5 条完整闭环，覆盖工具链元数据跨机迁移、`alias`/`note` 与 `show --json`、项目引用感知与安全确认弹窗、Doctor 上下文跳转、Projects 排序/批量标签/`.jdeck.json` 预览覆盖、Installed 排序、Download 隐藏已安装/归档格式筛选/重试、备份来源分类与 CLI `backups --kind`、进程雷达刷新间隔与 `http://localhost:<port>` 复制。

### 新增

1. **`SnapshotMaven` / `SnapshotGradle` 补齐 `alias` / `note`**（[`snapshot.rs`](crates/jdeck-core/src/snapshot.rs)）：严格脱敏且向后兼容旧版快照。
2. **`apply_snapshot` 支持 `apply_metadata`**（[`snapshot.rs`](crates/jdeck-core/src/snapshot.rs) / [`Settings.tsx`](src/pages/Settings.tsx)）：换机应用快照时可选同步 JDK / Maven / Gradle 的别名与备注。
3. **`maven current --json` / `gradle current --json` 补齐 `alias`**（[`tools.rs`](crates/jdeck-cli/src/tools.rs)）：与 `current --json` 100% 对称。
4. **CLI `jdk show` / `maven show` / `gradle show <selector> [--json]`**（[`main.rs`](crates/jdeck-cli/src/main.rs) / [`tools.rs`](crates/jdeck-cli/src/tools.rs)）：输出完整元数据与引用项目列表。
5. **Installed JDK 卡片显示「被 N 个项目引用」徽章**（[`Installed.tsx`](src/pages/Installed.tsx)）：悬停显示引用项目路径。
6. **Maven / Gradle 卡片显示「被 N 个项目引用」徽章**（[`Maven.tsx`](src/pages/Maven.tsx) / [`Gradle.tsx`](src/pages/Gradle.tsx)）。
7. **Projects 解绑项目二次确认弹窗**（[`Projects.tsx`](src/pages/Projects.tsx)）。
8. **Doctor 不可自动修复项上下文跳转按钮**（[`Doctor.tsx`](src/pages/Doctor.tsx)）。
9. **Projects 列表排序选择器**（[`Projects.tsx`](src/pages/Projects.tsx)）：支持 `默认 / 名称 / 状态 / 推荐主版本 / 标签`。
10. **Projects 批量标签操作**（[`Projects.tsx`](src/pages/Projects.tsx)）：为当前筛选项目批量设置/清空 `tag`。
11. **Projects 导出 `.jdeck.json` 预览与覆盖确认**（[`Projects.tsx`](src/pages/Projects.tsx)）。
12. **Installed 列表排序选择器**（[`Installed.tsx`](src/pages/Installed.tsx)）：支持 `默认 / 版本降序 / 体积降序 / 别名`。
13. **Download「隐藏已安装」+ 归档格式筛选 + 失败重试**（[`Download.tsx`](src/pages/Download.tsx)）。
14. **统一备份管家来源分类与 CLI `backups --kind`**（[`backups.rs`](crates/jdeck-core/src/backups.rs) / [`main.rs`](crates/jdeck-cli/src/main.rs) / [`Settings.tsx`](src/pages/Settings.tsx)）。
15. **JVM 进程雷达：刷新间隔选择（`5s/10s/30s`）+ 点击 `:port` 复制 `http://localhost:<port>`**（[`Processes.tsx`](src/pages/Processes.tsx)）。
16. **自动化测试、双语对齐与全仓 `2.5.0` 门禁**：新增 `classify_backup_identifies_env_maven_gradle`、`jdk_show_and_backups_kind_work_end_to_end`，详见 [`plan/V2_5_PLAN.md`](plan/V2_5_PLAN.md)。

---

## [2.4.0] - 2027-01-01

> 十二项功能迭代：`MavenInstall` / `GradleInstall` `alias`/`note` 对称、CLI `maven`/`gradle alias`/`note`、桌面端编辑 UI 与命令面板补齐、Download 免费商用筛选/三态排序/并发状态条、Projects 批量对齐预览、Doctor 一键修复全部可修复项、CLI `snapshot export --out`/`diff`、CLI `doctor --fix [--yes]`、进程雷达监听端口筛选与 `jcmd` 复制、Settings 存储与缓存总览卡片、自动化测试与全量离线门禁。

### 新增

1. **`MavenInstall` / `GradleInstall` 元数据对称**（[`model.rs`](crates/jdeck-core/src/model.rs) / [`selection.rs`](crates/jdeck-core/src/selection.rs) / [`maven/install.rs`](crates/jdeck-core/src/maven/install.rs) / [`gradle/install.rs`](crates/jdeck-core/src/gradle/install.rs)）：补齐 `#[serde(default)] alias` / `note`、`update_maven_meta` / `update_gradle_meta` 与别名匹配。
2. **CLI `maven`/`gradle alias`/`note`**（[`tools.rs`](crates/jdeck-cli/src/tools.rs)）：支持 `<id> <value|--clear>`，`ls` 输出 `alias=...`，`use <alias>` 可用。
3. **桌面端 Maven / Gradle 别名备注编辑与命令面板补齐**（[`Maven.tsx`](src/pages/Maven.tsx) / [`Gradle.tsx`](src/pages/Gradle.tsx) / [`CommandPalette.tsx`](src/components/CommandPalette.tsx)）：新增 `update_maven_meta` / `update_gradle_meta` IPC 与内联编辑 UI。
4. **Download 免费商用筛选、三态排序与并发槽位提示**（[`Download.tsx`](src/pages/Download.tsx)）：支持 `仅看可免费商用`、`默认 / 最小 / 最大` 排序及 `进行中 X / 2`。
5. **Projects 批量「按推荐版本对齐」**（[`Projects.tsx`](src/pages/Projects.tsx)）：聚合可匹配 `mismatch` 项目，确认弹窗预览后逐项对齐。
6. **Doctor 一键修复全部可修复项**（[`Doctor.tsx`](src/pages/Doctor.tsx)）：顺序执行带备份事务的自动修复并展示得分变化。
7. **CLI `snapshot export --out <file> [--force]` 与 `snapshot diff <file>`**（[`snapshot_cmd.rs`](crates/jdeck-cli/src/snapshot_cmd.rs)）：默认拒绝覆盖已有文件，`diff` 只输出差异项。
8. **CLI `doctor --fix [--yes]`**（[`jdk.rs`](crates/jdeck-cli/src/jdk.rs) / [`main.rs`](crates/jdeck-cli/src/main.rs)）：默认 `dry_run=true` 预览，`--yes` 执行自动修复。
9. **JVM 进程雷达：仅看监听端口与 `jcmd` 复制**（[`Processes.tsx`](src/pages/Processes.tsx)）：支持快速过滤监听端口进程与一键复制 `jcmd <pid> VM.flags`。
10. **Settings 存储与缓存总览卡片**（[`Settings.tsx`](src/pages/Settings.tsx)）：展示 JDK / Maven / Gradle / Backups 占比条与快捷跳转。
11. **自动化测试与 i18n 同步**：新增 `snapshot_export_out_refuses_overwrite_and_doctor_fix_dry_runs`，中英词典 100% Key 对齐。
12. **版本统一与分发模板同步**：全仓 6 处版本统一升至 `2.4.0`，同步 [`packaging/homebrew/jdeck.rb`](packaging/homebrew/jdeck.rb)，详见 [`plan/V2_4_PLAN.md`](plan/V2_4_PLAN.md)。

---

## [2.3.0] - 2027-01-01

> 十二项功能迭代：CLI `current`/`maven current`/`gradle current --json` 与 `projects tag`/`--tag`、快照纳入 `Jdk.alias`/`note` 与粘贴导入、Installed 搜索筛选与汇总、Doctor 状态筛选、备份管家自定义 `keep` 策略与预览、Settings 代理连通性测试、进程雷达线程快照检索与 `dumps/` 直达、命令面板检索与动作补齐、Projects 漂移汇总与快捷命令复制、自动化测试及全量 9 项离线门禁。

### 新增

1. **CLI `current` / `maven current` / `gradle current --json`**（[`main.rs`](crates/jdeck-cli/src/main.rs) / [`jdk.rs`](crates/jdeck-cli/src/jdk.rs) / [`tools.rs`](crates/jdeck-cli/src/tools.rs)）：补齐剩余只读查询命令的 JSON 输出（pure std `json_str` 零新依赖）。
2. **CLI `projects tag` 与 `projects --tag`**（[`jdk.rs`](crates/jdeck-cli/src/jdk.rs)）：支持 `projects tag <path|name> <tag|--clear>` 与 `projects --tag <tag> [--json]`。
3. **环境快照纳入 `Jdk.alias` / `note` 与粘贴导入**（[`snapshot.rs`](crates/jdeck-core/src/snapshot.rs) / [`Settings.tsx`](src/pages/Settings.tsx)）：严格脱敏前提下向后兼容旧版快照，Settings 支持粘贴 JSON 预览差异。
4. **Installed 搜索、厂商筛选与磁盘占用汇总条**（[`Installed.tsx`](src/pages/Installed.tsx)）：顶部显示总数、LTS 数与合计 MB，支持多字段实时过滤。
5. **Doctor 检查项状态筛选栏**（[`Doctor.tsx`](src/pages/Doctor.tsx)）：点击顶部健康徽章切换 `全部 / 警告与错误 / 已通过`（不影响报告导出）。
6. **统一备份管家自定义 `keep` 策略、预览与清单展开**（[`system.rs`](src-tauri/src/commands/system.rs) / [`Settings.tsx`](src/pages/Settings.tsx)）：支持 `5 / 10 / 20 / 50` 份、`dry_run` 释放空间预览与备份明细展开。
7. **Settings 网络代理一键连通性测试**（[`mirror_probe.rs`](crates/jdeck-core/src/mirror_probe.rs) / [`system.rs`](src-tauri/src/commands/system.rs) / [`Settings.tsx`](src/pages/Settings.tsx)）：复用系统 `curl` 按需只读探测 HTTPS 连通性与耗时。
8. **JVM 进程雷达：线程快照检索与 `dumps/` 目录直达**（[`Processes.tsx`](src/pages/Processes.tsx)）：`DumpView` 增加关键词搜索与 `DEADLOCK` / `BLOCKED` / `WAITING` 快捷过滤，并提供 `dumps/` 直达按钮。
9. **全局命令面板（`Ctrl/Cmd+K`）补齐**（[`CommandPalette.tsx`](src/components/CommandPalette.tsx)）：JDK 搜索纳入 `note`、项目搜索纳入 `tag`，新增「打开 `dumps/`」与「复制脱敏快照 JSON」动作。
10. **Projects 漂移汇总与终端命令复制**（[`Projects.tsx`](src/pages/Projects.tsx)）：顶部新增可折叠漂移汇总视图，项目行增加复制 `cd "<path>" && jdeck-cli current` 快捷按钮。
11. **自动化测试与 i18n 同步**：新增 `current_json_and_projects_tag_work_end_to_end`、`snapshot_jdk_preserves_alias_and_note_and_parses_legacy`，中英词典 100% Key 对齐。
12. **版本统一与全量 9 项离线门禁**：全仓 6 处版本统一升至 `2.3.0`，详见 [`plan/V2_3_PLAN.md`](plan/V2_3_PLAN.md)。

---

## [2.2.0] - 2026-12-31

> 十项功能迭代：JDK 别名/备注编辑 UI 与 CLI `jdk alias`/`note`、统一备份管家桌面端卡片、项目分组标签与状态汇总条、进程雷达导出 JSON & `-Xms`/`server.port`、Download 体积排序、Doctor 健康分布条、CLI `status --json`/`backups --json` 与全量 9 项门禁验证。

### 新增

1. **JDK 别名与备注编辑 UI**（[`management.rs`](crates/jdeck-core/src/management.rs) + [`Installed.tsx`](src/pages/Installed.tsx)）：新增 `update_jdk_meta`（别名唯一性校验），支持内联编辑与清空。
2. **CLI `jdk alias` / `jdk note` & `ls` 别名展示**（[`main.rs`](crates/jdeck-cli/src/main.rs) / [`jdk.rs`](crates/jdeck-cli/src/jdk.rs)）：支持无 GUI 编辑并在 `ls` 输出 `alias=...`。
3. **统一备份总览与安全裁剪桌面端卡片**（[`system.rs`](src-tauri/src/commands/system.rs) + [`Settings.tsx`](src/pages/Settings.tsx)）：展示备份份数与总占用，并提供「保留最近 10 份」二次确认清理。
4. **项目分组标签 `Project.tag`**（[`model.rs`](crates/jdeck-core/src/model.rs) / [`projects.rs`](crates/jdeck-core/src/projects.rs) / [`Projects.tsx`](src/pages/Projects.tsx)）：`#[serde(default)] tag` 向后兼容，支持按标签筛选与内联编辑。
5. **Projects 状态汇总条**（[`Projects.tsx`](src/pages/Projects.tsx)）：顶部显示 `匹配 / 不一致 / 缺失 JDK` 计数。
6. **JVM 进程雷达导出 JSON 与 `-Xms` / `server.port` 徽章**（[`Processes.tsx`](src/pages/Processes.tsx)）：新增「复制 JSON」按钮与行内 `-Xms` / `:port` 徽章。
7. **Download 体积排序**（[`Download.tsx`](src/pages/Download.tsx)）：支持默认/按体积最小排序切换。
8. **Doctor 顶部健康分布摘要条**（[`Doctor.tsx`](src/pages/Doctor.tsx)）：评分旁展示 `通过 / 警告 / 错误` 计数与水平健康条。
9. **CLI `status --json` 与 `backups --json`**（[`snapshot_cmd.rs`](crates/jdeck-cli/src/snapshot_cmd.rs) / [`main.rs`](crates/jdeck-cli/src/main.rs)）：实现只读 CLI 100% JSON 化。
10. **新功能测试与全量门禁**：新增 `update_jdk_meta_sets_validates_uniqueness_and_clears`、`project_tag_defaults_none_and_is_preserved_on_rebind`、`jdk_alias_and_note_update_and_display_in_ls` 与 `status --json`/`backups --json` 集成测试。

---

## [2.1.0] - 2026-12-31

> 十项功能大版本：项目筛选与漂移巡检、Doctor 报告复制、JDK 别名/备注、进程雷达统计与快捷复制、BuildTools 双镜像速览、统一备份管家、数据目录直达与全局快捷键 `Ctrl/Cmd+1..7`。

### 新增

1. **项目列表搜索与状态筛选**（[`Projects.tsx`](src/pages/Projects.tsx)）：实时名称/路径过滤与 `全部`/`匹配`/`不一致`/`缺少 JDK` 标签。
2. **项目漂移巡检 `jdeck-cli projects --drift`**（[`projects.rs`](crates/jdeck-core/src/projects.rs)）：检测目录缺失、JDK 不一致及 Maven/Gradle 与 `.jdeck.json` 漂移。
3. **Doctor 一键复制诊断报告**（[`Doctor.tsx`](src/pages/Doctor.tsx)）：支持复制 Markdown 与 JSON 报告。
4. **JDK 别名与备注**（[`model.rs`](crates/jdeck-core/src/model.rs) / [`selection.rs`](crates/jdeck-core/src/selection.rs)）：支持 `#[serde(default)] alias` / `note` 与 `jdeck-cli use <alias>`。
5. **JVM 进程雷达统计与快捷复制**（[`Processes.tsx`](src/pages/Processes.tsx)）：顶部汇总总数与总 RSS 内存，点击 PID / 端口即可复制，并显示 `-Xmx` / `profile` 徽章。
6. **Build Tools 双镜像速览**（[`BuildTools.tsx`](src/pages/BuildTools.tsx)）：Tab 头部直接展示 Maven / Gradle 当前生效镜像预设。
7. **统一备份总览与安全裁剪**（[`backups.rs`](crates/jdeck-core/src/backups.rs) + `jdeck-cli backups [prune --keep N [--yes]]`）：默认 `dry_run=true` 只读预览。
8. **Settings 快捷打开数据目录**（[`Settings.tsx`](src/pages/Settings.tsx) + `open_data_dir`）：一键打开 `JDECK_HOME` / `backups` / `dumps`。
9. **全局快捷键 `Ctrl/Cmd+1..7` 与命令面板扩充**（[`App.tsx`](src/App.tsx) / [`CommandPalette.tsx`](src/components/CommandPalette.tsx)）：直达 7 个主页面、打开 `JDECK_HOME`、复制 Doctor Markdown 报告、按 JDK 别名检索。
10. **新功能单元测试与全量门禁**：新增 `jdk_alias_resolves_like_id` 与 `list_and_prune_backups_respects_keep_and_dry_run`，并通过 `scripts/verify-all.ps1` 全量 9 项门禁。

---

## [2.0.0] - 2026-12-30

> **JDeck `v2.0.0` 里程碑版**：零破坏兼容 `config.json` `schema_version = 1`，补齐 `v0.8`–`v1.9` CLI 真实二进制集成测试（**157 Rust + 28 Node 全绿**），通过 `verify-all.ps1` 全量 9 项门禁并交付 `v2.0.0` Windows 绿色便携包。

### 新增

- **M56 · CLI 集成测试覆盖补齐**
  - [`crates/jdeck-cli/tests/cli.rs`](crates/jdeck-cli/tests/cli.rs) 新增 5 项真实二进制集成测试，覆盖 `ls/projects/maven ls/gradle ls/doctor --json`、`doctor --strict`、`env --shell sh|pwsh|cmd`、`completions bash|zsh|pwsh` 与 `init [--force]`。
- **M57 · 全量门禁与 `v2.0.0` 便携包**
  - 通过 `scripts/verify-all.ps1` 全量 9 项离线门禁。
  - 构建全新 `v2.0.0` Windows x64 Release 绿色便携包，同步 `packaging/scoop/jdeck.json` 与 `packaging/winget/ruY9527.JDeck.yaml`。
- **M58 · 文档与版本统一**
  - 新增 [`plan/V2_0_PLAN.md`](plan/V2_0_PLAN.md)，全仓 6 处版本统一升至 `2.0.0`，更新 `README.md`、`README_EN.md`、`plan/PROGRESS.md`。

---

## [1.9.0] - 2026-12-29

> 全工作区真机回归加固：修复测试导入与 `doctor` 退出码回归，实现 **152 Rust + 28 Node 全绿** 与 `clippy --workspace --all-targets -D warnings` 零警告。

### 修复

- 补回 `v0.6.0` 拆解时遗漏的 5 处测试导入（`gradle/tests.rs` 中的 `preset_slug`、`OFFICIAL`、`AtomicBool`，`maven/tests.rs` 中的 `AtomicBool`）。
- 修复 `jdeck-cli doctor` 非 `--strict` 模式误返回非 0 退出码的回归（恢复默认退出 0，仅 `--strict` 在有警告或错误时退出 1）。

### 新增

- 新增一键本地门禁脚本 [`scripts/verify-all.ps1`](scripts/verify-all.ps1) 与 [`plan/V1_9_PLAN.md`](plan/V1_9_PLAN.md)。
- 刷新 `README.md`、`README_EN.md`、`plan/PROGRESS.md` 的真实测试基线为 **152 项 Rust + 28 项 Node**（0 失败、0 忽略）。

---

## [1.8.0] - 2026-12-29

> Winget 分发清单模板（Scoop + Winget + Homebrew 三件套齐平）与全新 `v1.8.0` Windows 绿色便携包交付。

### 新增

- **M51 · Winget 分发清单模板**
  - 新增 [`packaging/winget/ruY9527.JDeck.yaml`](packaging/winget/ruY9527.JDeck.yaml) 并同步 [`packaging/README.md`](packaging/README.md)。
  - 新增 [`plan/V1_8_PLAN.md`](plan/V1_8_PLAN.md)，更新 `plan/PROGRESS.md` 与全仓版本号至 `1.8.0`。
- **M52 · `v1.8.0` Windows 绿色便携包**
  - 通过 `scripts/package-portable.ps1 -Build` 构建包含 `v1.1`–`v1.8` 全部改进的 Windows x64 Release 便携包。

---

## [1.7.0] - 2026-12-29

> 只读 CLI 列表命令 100% `--json` 齐平（`maven ls --json` / `gradle ls --json`）与 macOS Homebrew Cask 分发模板。

### 新增

- **M49 · `maven ls --json` & `gradle ls --json`**
  - [`maven/install.rs`](crates/jdeck-core/src/maven/install.rs) 新增 `mavens_to_pretty_json`，[`gradle/install.rs`](crates/jdeck-core/src/gradle/install.rs) 新增 `gradles_to_pretty_json`。
  - `jdeck-cli maven ls [--json]` 与 `jdeck-cli gradle ls [--json]` 支持机器可读 JSON 输出，至此全部只读列表命令均支持 `--json`。
- **M50 · macOS Homebrew Cask 模板与文档对齐**
  - 新增 [`packaging/homebrew/jdeck.rb`](packaging/homebrew/jdeck.rb) 与 [`packaging/README.md`](packaging/README.md)。
  - 新增 [`plan/V1_7_PLAN.md`](plan/V1_7_PLAN.md)，更新 `plan/PROGRESS.md` 与全仓版本号至 `1.7.0`。

---

## [1.6.0] - 2026-12-29

> 只读 CLI 全量 `--json` 齐平（`ls --json` / `ps --json`）与 Scoop 便携版分发清单模板。

### 新增

- **M47 · 只读 CLI `--json` 齐平**
  - [`model.rs`](crates/jdeck-core/src/model.rs) 新增 `jdks_to_pretty_json`，[`jvm.rs`](crates/jdeck-core/src/jvm.rs) 新增 `processes_to_pretty_json`。
  - `jdeck-cli ls [--json]` / `list [--json]` 与 `jdeck-cli ps [--json]` 支持机器可读 JSON 输出。
- **M48 · Scoop 分发清单与文档对齐**
  - 新增 [`packaging/scoop/jdeck.json`](packaging/scoop/jdeck.json) 与 [`plan/V1_6_PLAN.md`](plan/V1_6_PLAN.md)。
  - 更新 `plan/PROGRESS.md` 与全仓版本号至 `1.6.0`。

---

## [1.5.0] - 2026-12-29

> CI 版本一致性门禁、`jdeck-cli projects --json` 与 `plan/PROGRESS.md` 文档闭环。

### 新增

- **M45 · CI 门禁与 `projects --json`**
  - [`.github/workflows/desktop.yml`](.github/workflows/desktop.yml) 的 `checks` job 接入 `npm run check:versions`。
  - `projects.rs` 新增 `list_projects_to_pretty_json`；`jdeck-cli projects [--json]` 支持机器可读 JSON 输出。
- **M46 · 文档闭环与版本统一**
  - [`plan/PROGRESS.md`](plan/PROGRESS.md) 补齐 `v0.5.0`–`v1.5.0` 演进索引表，新增 [`plan/V1_5_PLAN.md`](plan/V1_5_PLAN.md)。
  - 全仓版本统一升至 `1.5.0`。

---

## [1.4.0] - 2026-12-29

> 工程质量与键盘流收尾：版本一致性自动校验、命令面板对齐与 `maven/backup.rs` 拆解。

### 新增

- **M42 · 版本一致性校验与命令面板对齐**
  - 新增 [`scripts/verify-versions.mjs`](scripts/verify-versions.mjs) 与 `npm run check:versions`，自动校验全仓 6 处版本号严格一致。
  - [`CommandPalette.tsx`](src/components/CommandPalette.tsx) 补齐：复制 Maven `toolchains.xml`、复制 IDEA `misc.xml`、跳转构建工具镜像测速。
- **M43 · `maven/backup.rs` 拆解**
  - 将备份读写、裁剪与 compare-before-restore 逻辑从 `maven/mod.rs` 拆分至 [`crates/jdeck-core/src/maven/backup.rs`](crates/jdeck-core/src/maven/backup.rs)，对外接口不变。
- **M44 · 版本与文档对齐**
  - 新增 [`plan/V1_4_PLAN.md`](plan/V1_4_PLAN.md)，全仓版本统一升至 `1.4.0`。

---

## [1.3.0] - 2026-12-29

> 镜像测速桌面端 UI 闭环、进程雷达内存排序与 Projects 一键按 `.jdeck.json` 对齐。

### 新增

- **M39 · 镜像测速桌面端 UI 闭环**
  - 新增可复用组件 [`MirrorBenchmark.tsx`](src/components/MirrorBenchmark.tsx)（按需点击触发、零后台定时器、仅展示推荐与显式应用回调），接入 `Maven.tsx` 与 `Gradle.tsx`。
- **M40 · 进程雷达内存排序 & Projects 对齐 `.jdeck.json`**
  - [`Processes.tsx`](src/pages/Processes.tsx) 新增「默认排序 / 按内存降序」切换。
  - [`Projects.tsx`](src/pages/Projects.tsx) 新增「按 `.jdeck.json` 对齐」按钮。
- **M41 · 版本与文档对齐**
  - 新增 [`plan/V1_3_PLAN.md`](plan/V1_3_PLAN.md)，全仓版本统一升至 `1.3.0`。

---

## [1.2.0] - 2026-12-29

> `.sdkmanrc` 三件套全对称、Projects Wrapper 精确联动与漂移感知、Installed 导出面板重构、只读镜像测速与 `jdeck-cli doctor --strict`。

### 新增

- **M36 · 全链路工具链对称闭环**
  - [`selection.rs`](crates/jdeck-core/src/selection.rs)：`resolve_maven` / `resolve_gradle` 补齐 `.sdkmanrc` 只读兜底（`maven=`、`gradle=`），与 `resolve()` 完全对称。
  - [`Projects.tsx`](src/pages/Projects.tsx)：消费 `wrapper_maven_version` / `wrapper_gradle_version`，提供「对齐 Wrapper」按钮与缺失提示；当 `.jdeck.json` 声明版本与本地绑定不一致时高亮漂移徽章。
- **M37 · 导出体验重构与只读镜像源测速**
  - [`Installed.tsx`](src/pages/Installed.tsx)：英雄卡片收纳为「IDE / 工具链导出」折叠预览面板，统一支持 VS Code JSON、Gradle 属性、`sh` / `pwsh` / `cmd` export、Maven `toolchains.xml` 与 IDEA `misc.xml`。
  - 新增 [`mirror_probe.rs`](crates/jdeck-core/src/mirror_probe.rs)（`downloads` feature 下编译）：复用系统 `curl` 强制 HTTPS 短超时测速，支持 CLI `jdeck-cli mirror bench` 与桌面端 `bench_mirrors` 命令。
- **M38 · CI 严格门禁与版本收尾**
  - `jdeck-cli doctor [--json] [--strict]`：支持在存在 `Warning`（`--strict`）或 `Error` 时返回退出码 `1`。
  - 新增 [`plan/V1_2_PLAN.md`](plan/V1_2_PLAN.md)，全仓版本统一升至 `1.2.0`。

---

## [1.1.0] - 2026-12-29

> Wrapper 精确版本解析、`.sdkmanrc` 只读兼容、Maven `toolchains.xml` / IDEA 片段导出与 `src-tauri` 警告清零。

### 新增

- **M33 · `src-tauri` 警告清零与 Wrapper 精确版本解析**
  - 精简 `src-tauri/src/commands/{mod,jdk,maven,gradle,projects,system,terminal}.rs` 导入头，消除 `v1.0.0` 构建时的全部 14 条 `unused_imports` 警告。
  - `projects.rs` 的 `ProjectInspection` 新增 `wrapper_maven_version` / `wrapper_gradle_version`（`#[serde(default)]`）。
- **M34 · `.sdkmanrc` 只读兼容与 IDE 工具链片段导出**
  - `selection.rs` 新增 `.sdkmanrc` 只读兜底解析（支持 `#` 注释与 `21.0.2-tem` 厂商后缀剥离，绝不改写用户文件）。
  - `Installed.tsx` 新增一键复制 Maven `toolchains.xml` 与 IntelliJ IDEA `misc.xml` 语言级别片段，双语词条同步对齐。
- **M35 · 文档与版本统一**
  - 新增 [`plan/V1_1_PLAN.md`](plan/V1_1_PLAN.md)，全仓版本统一升至 `1.1.0`。

---

## [1.0.0] - 2026-12-28

> **JDeck 首个正式稳定版（GA）**：冻结 `1.x` 配置、`.jdeck.json`、脱敏快照与 CLI 契约，完整交付 JDK / Maven / Gradle 三套多版本管理、跨平台终端接入、进程雷达与全双语界面。

### 里程碑总览（`v0.1.0` → `v1.0.0`）

- **多版本管理与极简 Shim 热切换**：JDK、Apache Maven 与 Gradle 全支持本地导入、精选目录、HTTPS + 校验和安全安装、隔离提交回滚与 Shim 热切换。
- **团队可复现配置与换机快照**：项目级 `.jdeck.json` / `.java-version` 支持 JDK / Maven / Gradle 三件套（含 GUI 导出与差异感知徽章）；脱敏环境快照支持导出、预览、缺失引导与勾选应用。
- **跨平台终端接入**：Windows CMD AutoRun / PowerShell Profile 与 macOS/Linux Unix Shell（`zsh` / `bash`）托管块接入，全部支持备份与 compare-before-restore 安全卸载。
- **运行中 JVM 进程雷达与双语诊断**：支持 PID / 端口 / 内存 / 命中 JDK 过滤、线程快照与二次校验终止；Doctor 全部体检项均已结构化双语化并支持 JSON 输出。
- **伴生 CLI**：完整覆盖 `ls` / `current` / `use` / `local` / `projects` / `maven` / `gradle` / `init` / `ps` / `status [--disk]` / `env [--shell]` / `jdk import|rm` / `completions` / `snapshot` / `doctor [--json]`。

### 兼容性与稳定性承诺

- `config.json` 保持 `schema_version = 1`，`v0.1.0`–`v0.9.0` 配置可直接平滑升级。
- 未引入静默无签名自动更新；签名热更新保留在 [`plan/RELEASE_SIGNING.md`](plan/RELEASE_SIGNING.md) 供 `v1.1.0+` 按需启用。
- 详见 [`plan/V1_0_PLAN.md`](plan/V1_0_PLAN.md) 与 [`plan/V1_0_CHECKLIST.md`](plan/V1_0_CHECKLIST.md)。

---

## [0.9.0] - 2026-12-28

> Pre-1.0 Polish：Doctor 100% 双语化收尾、CLI 自动补全与 JDK 安全卸载、进程雷达 JDK 筛选及 `v1.0.0` 验收清单。

### 新增

- **M27 · Doctor 100% 全量双语收尾**
  - [`doctor.rs`](crates/jdeck-core/src/doctor.rs) 为剩余 `user-path`（Win/Unix）、`shell-java-home`、`java-javac`、`multiple-java`、`oracle-javapath` 补齐 `detail_key` + `params`，并在 `zh-CN.ts` / `en-US.ts` 同步补齐词条。
- **M28 · CLI 自动补全、JDK 卸载与进程雷达增强**
  - `jdeck-cli completions <bash|zsh|pwsh>`：零依赖输出补全脚本。
  - `jdeck-cli jdk rm <id> [--yes]`：复用 `management::remove_jdk`，默认只读预览（`dry_run=true`），删除须显式传 `--yes`。
  - `Processes.tsx` 新增按命中 JDK 的快捷过滤标签。
- **M29 · `v1.0.0` 就绪度清单与版本收尾**
  - 新增 [`plan/V0_9_PLAN.md`](plan/V0_9_PLAN.md) 与 [`plan/V1_0_CHECKLIST.md`](plan/V1_0_CHECKLIST.md)。
  - 全仓版本（含 `website/src/lib/github.ts`）统一升至 `0.9.0`。

---

## [0.8.0] - 2026-12-28

> Doctor 100% 双语化、项目卡片感知 `.jdeck.json` 工具链、`jdeck-cli env` / `doctor --json` / `status --disk` 以及官网兜底版本对齐。

### 新增

- **M24 · Doctor 双语化与 `.jdeck.json` 差异感知**
  - `doctor.rs` 新增 `check_i18n`，为 `shims`、`process-path`、`mvn-shim`、`gradle-shim`、`project-jdeck-json` 等核心体检项补齐 `title_key` / `detail_key` + `params`，并同步完善 `zh-CN.ts` / `en-US.ts`（含 `doctor.check.project-jdeck-json.title`）。
  - `projects.rs` 的 `ProjectInspection` 新增 `declared_maven` / `declared_gradle`（`#[serde(default)]`）；`Projects.tsx` 项目卡片直接展示 `.jdeck.json` 声明的 Maven / Gradle 版本。
- **M25 · CLI 自动化增强**
  - `jdeck-cli env [--shell sh|pwsh|cmd]`：只读输出可直接 `eval` / `Invoke-Expression` 的 `JAVA_HOME`、`M2_HOME`、`MAVEN_HOME`、`GRADLE_HOME` 与 `PATH`。
  - `jdeck-cli doctor --json`：输出机器可读 JSON 体检报告。
  - `jdeck-cli status --disk`：追加托管 JDK / Maven / Gradle 与 Maven 残留文件的只读体积汇总。
- **M26 · 官网对齐与版本统一**
  - 更新 `website/src/lib/github.ts` 的 `FALLBACK_VERSION` 与全仓版本号至 `0.8.0`，新增 [`plan/V0_8_PLAN.md`](plan/V0_8_PLAN.md)。

---

## [0.7.0] - 2026-12-28

> 桌面端 Unix Shell 接入与 `.jdeck.json` 导出闭环、Doctor 项目配置校验、CLI 总览与导入，以及 `README` 全仓版本对齐。

### 新增

- **M21 · 桌面端功能闭环**
  - `src-tauri/src/commands/terminal.rs` 与 `lib.rs` 注册 `install_unix_profile` / `remove_unix_profile`；`TerminalConnection.tsx` 在 macOS / Linux 平台提供 `zsh` / `bash` 接入与卸载界面。
  - `src-tauri/src/commands/projects.rs` 与 `lib.rs` 注册 `write_project_jdeck_json`；`Projects.tsx` 项目卡片新增「导出 `.jdeck.json`」操作（默认不覆盖已有文件）。
  - `CommandPalette.tsx` 新增一键复制 `org.gradle.java.home` 与 Shell `export JAVA_HOME` 快捷命令。
- **M22 · 诊断升级与 CLI 总览**
  - `doctor.rs` 新增已绑定项目 `.jdeck.json` 语法与字段冲突检查（`project-jdeck-json`）。
  - `jdeck-cli` 新增 `status`（一行汇总 JDK / Maven / Gradle / 镜像 / 终端接入状态）与 `jdk import <dir>`。
- **M23 · 全仓文档对齐**
  - 全仓版本统一至 `0.7.0`，同步更新 [`README.md`](README.md)、[`README_EN.md`](README_EN.md) 与 [`plan/V0_7_PLAN.md`](plan/V0_7_PLAN.md)。

---

## [0.6.0] - 2026-12-28

> 全工具链 `.jdeck.json`、环境快照补齐 Gradle、Unix Shell 终端接入与 CLI 镜像/缓存/初始化闭环。

### 新增

- **M18 · 全工具链团队一致性**
  - `selection.rs` 与 `projects.rs` 扩展 `.jdeck.json` 支持可选 `maven_id` / `maven_version` / `gradle_id` / `gradle_version`，兼容旧版及仅声明部分工具的文件；解析优先级保持 `JDECK_*_VERSION` > 就近 `.jdeck.json` > 项目绑定 > 全局激活，冲突选择器显式报错。
  - `snapshot.rs` 新增 `SnapshotGradle`（严格脱敏，不含本机路径），`export` / `preview` / `apply` 全流程支持 Gradle 版本比对与就绪项激活；兼容无 `gradles` 字段的旧版快照。Settings 快照卡片新增 Gradle 缺失提示。
- **M19 · Unix Shell 接入、CLI 闭环与 IDE 助手增强**
  - 新增 `crates/jdeck-core/src/terminal/unix_profile.rs`，采用托管标记块幂等管理 `~/.zshrc` / `~/.bashrc`，写入前备份并生成 receipt，卸载执行 compare-before-restore，保留块外用户修改并拒绝损坏标记。
  - `jdeck-cli` 新增 `maven mirror`、`maven cache scan|clean [--yes]`、`gradle mirror`、`gradle cache ls|clean <dir> [--yes]` 与 `init [--jdk] [--maven] [--gradle] [--force]`（共享 `projects::write_jdeck_json`）。
  - `Installed.tsx` 新增一键复制 `org.gradle.java.home` 属性与 Shell `export JAVA_HOME` 语句。
- **M20 · 文档与版本债务清偿**
  - 统一升级全仓版本至 `0.6.0`，补齐 `v0.5.0` 与 `v0.6.0` 的更新日志与 [`plan/V0_6_PLAN.md`](plan/V0_6_PLAN.md)。

### 兼容性与安全

- `config.json` 保持 `schema_version = 1`；未引入任何未缓存的外部 crate 或 npm 依赖。
- 缓存清理 CLI 默认只读预览（`dry_run=true`），删除必须显式传入 `--yes`。
- Unix Profile 所有测试均使用隔离临时目录，不触碰真实用户配置。

---

## [0.5.0] - 2026-12-28

> Gradle 多版本热切换、安全缓存治理、诊断全面双语化、CLI 对齐与 VS Code 配置助手。

### 新增

- **M15 · Gradle 多版本管理与 Shim 热切换**：`config.json` 新增 `gradles` / `active_gradle_id` / `gradles_dir` / `Project.gradle_id`（均 `#[serde(default)]`）；`gradle.rs` 支持本地导入、精选目录、HTTPS + SHA-256 安全安装、激活与受保护删除；`SHIM_TOOLS` 新增 `gradle`；CLI 新增 `gradle ls|current|use|local`。
- **M16 · 安全缓存治理与诊断全面双语化**：`doctor.rs` 增加 `title_key` / `detail_key` / `params` 结构化双语输出；`maven.rs` 支持扫描/清理 `*.lastUpdated` 与 `_remote.repositories` 残留文件；`gradle.rs` 支持列出/安全清理 `caches/` 子目录。
- **M17 · CLI 对齐与 IDE 配置助手**：`jdeck-cli` 新增 `ps` 与 `snapshot export|preview|apply`；`Installed.tsx` 新增一键复制 `JAVA_HOME` 与 VS Code `java.configuration.runtimes` JSON。

---

## [0.4.0] - 2026-12-12

> JVM 进程雷达、Maven 多版本热切换、全局命令面板与脱敏环境快照换机。

### 新增

- **M12 · 运行中 JVM 进程雷达**（`crates/jdeck-core/src/jvm.rs`）
  - Windows 通过只读系统 CIM 查询 `java.exe` / `javaw.exe`，结合 `netstat -ano -p tcp` 得到监听端口；macOS 使用 `ps` + `lsof`。纯函数解析 `-jar`、主类、`-cp` 跳参、`-Xmx` / `-Xms`、Spring profile 与 `server.port`，并从可执行文件路径反推已安装 JDK。
  - 新增 IPC `list_jvm_processes` / `terminate_jvm_process` / `capture_thread_dump` / `save_thread_dump`；终止前重新扫描并二次确认 PID 仍属于 Java 进程，线程快照只调用目标 JDK 的 `jstack` / `jcmd`（10 秒超时、16 MiB 上限），仅写入 `<JDECK_HOME>/dumps/`。
  - 新页面「进程雷达」：搜索、手动刷新、可选 5 秒自动刷新（离开页面即停止）、端口/内存/JDK 徽章、命令行展开复制、Thread Dump 查看/复制/保存、终止二次确认。
- **M13 · Maven 多版本安装与 Shim 热切换**
  - `config.json` 新增 `mavens`、`active_maven_id`、`mavens_dir`、`ProjectBinding.maven_id`，全部 `#[serde(default)]`，`schema_version` 仍为 `1`。
  - `maven.rs` 新增本地导入（`maven-core-*.jar` 精确版本、幂等登记）、精选稳定版目录（3.9.9 / 3.9.8 / 3.8.8 / 3.6.3）、在线安全安装（复用 `transport.rs`、代理、进度、取消、SHA-512 校验、`bsdtar` 路径穿越防护、隔离提交与回滚）、激活切换与边界保护的删除。
  - `mvn` 加入 Shim 部署清单与 manifest 允许列表，并兼容旧 manifest 平滑升级；优先级 `JDECK_MAVEN_VERSION` > 项目绑定 > 全局激活，注入 `M2_HOME` / `MAVEN_HOME` / 当前 `JAVA_HOME`，透传标准流与退出码。
  - `jdeck-cli` 新增 `maven ls`、`maven current`、`maven use <id|version>`；构建工具页 Maven Tab 顶部整合版本管理区块。
- **M14 · 全局命令面板与脱敏快照**
  - 零新增依赖的 `CommandPalette.tsx`：`Ctrl/Cmd+K` 全局快捷键与侧边栏入口，模糊搜索、方向键/回车/Esc、自动滚动聚焦；覆盖 JDK/Maven 切换、镜像、页面、项目目录、主题语言与体检。
  - `snapshot.rs`：严格白名单导出（无路径、用户名或代理密码）、差异预览、勾选应用（镜像沿用既有备份事务，偏好沿用 `save_settings`，版本自动激活仅针对已就绪项）与缺失版本下载引导。
  - Settings 新增「环境快照与换机迁移」卡片（导出/复制/下载、导入预览、勾选应用）。
  - 官网与文档同步 `v0.4.0`，新增版本兜底与特性文案。

### 变更

- 全项目版本统一为 `0.4.0`；`jdeck-shim` 的 `JAVA_TOOLS` 保持精简，`SHIM_TOOLS` 仅新增 `mvn`。
- 测试基线从 118 项 Rust + 28 项 Node 增长到 **137 项 Rust + 28 项 Node**；既有测试未修改、未放宽、未 `#[ignore]`。

### 兼容性

- `schema_version` 仍为 `1`；`v0.1.0`–`v0.3.0` 的 `config.json` 缺少 Maven 字段时自动补空，项目绑定的 `maven_id` 补 `null`。
- 未引入任何新外部 crate 或 npm 包；`cargo check -p jdeck-core --no-default-features --offline --locked` 仍通过。

### 安全

- 终止进程前二次校验 PID 仍为 `java` / `javaw`；隔离集成测试只终止自己创建的非 Java 子进程。
- 快照导出采用字段白名单，单元测试断言不含本机路径、用户名或代理凭据。
- Maven 在线安装强制 HTTPS、校验 SHA-512、拒绝路径穿越与目录链接，删除时保护激活/绑定版本；所有测试仅使用临时目录。

### 交付产物（Windows x64）

| 产物 | 路径 |
| :--- | :--- |
| 便携 ZIP | `output/portable/JDeck_0.4.0_x86_64-pc-windows-msvc_portable_2b9473e6b997.zip` |
| NSIS 安装包 | `target/release/bundle/nsis/JDeck_0.4.0_x64-setup.exe` |
| MSI 安装包 | `target/release/bundle/msi/JDeck_0.4.0_x64_en-US.msi` |

摘要见 `output/v0.4.0-windows-SHA256SUMS.txt`。

---

## [0.3.0] - 2026-12-10

> 中英双语界面与原生托盘、Gradle 镜像源管家、应用内版本更新检查。

### 新增

- **中英双语国际化（i18n，前端 + 原生托盘）**
  - 零依赖强类型 TypeScript 词典：`src/i18n/zh-CN.ts`（`as const` 生成 `MessageKey`）、`src/i18n/en-US.ts`（`as const satisfies Messages`，Key 缺失或多余直接编译失败）、`src/i18n/index.ts`（`resolveLocale` / `formatMessage` / `t` / `useI18n`）。
  - 未引入任何第三方 i18n 包；`useI18n()` 用 `useSyncExternalStore` 订阅模块级语言，切换即时生效。
  - 界面全量替换硬编码中文：`App.tsx`、Installed、Download、Projects、Build tools、Doctor、Settings、`TerminalConnection`，以及 `lib/ipc.ts` 的桌面应用提示。
  - Settings「外观与语言」新增界面语言选择器（跟随系统 / 简体中文 / English），保存后界面与托盘立即生效。
  - 原生托盘菜单项（`尚未选择 Java 环境` / `打开 JDeck` / `设置` / `退出`）与 Tooltip（`JDeck · Java 环境控制台`）由同一映射随 `config.language` 切换。
  - 系统语言探测：Windows 读取 `HKCU\Control Panel\International\LocaleName`（只读），其他平台读取 `LC_ALL` / `LC_MESSAGES` / `LANG`；无法判定时回落简体中文。
- **Gradle 镜像源与缓存管家**（`crates/jdeck-core/src/gradle.rs`）
  - 探测 `GRADLE_USER_HOME`（仅接受绝对路径）或 `~/.gradle`，识别 `init.d/jdeck-mirrors.gradle` 的存在性、归属与预设。
  - 一键切换官方源 / 阿里云 / 腾讯云 / 华为云。通过 Gradle **官方 `init.d` 机制**映射 `mavenCentral()` / `google()` / `gradlePluginPortal()`，**不修改任何项目的 `build.gradle`**。
  - 展示 `caches` 体积、`gradle` 可执行文件与版本（缺失时友好提示，不报错）、备份清单。
  - 写入前置备份（原脚本 + after 快照 + JSON receipt，位于 `<JDECK_HOME>/backups/`），同目录临时文件 `sync_all` 后原子替换；脚本被手工改写（托管标记存在但与任何预设都不一致）或同名文件非 JDeck 生成时**拒绝覆盖**；恢复执行 compare-before-restore。
  - 幂等：内容未变化时不写盘、不产生新备份；官方源在无托管脚本时为空操作。
- **应用内版本更新检查**（`crates/jdeck-core/src/updater.rs`）
  - 复用 `transport::CurlClient`（系统 `curl`，强制 HTTPS、`--proto =https`、遵循用户代理配置、`--max-time`、可取消）请求 `https://api.github.com/repos/<owner>/<repo>/releases/latest`。
  - 版本比较使用 `semver`，忽略 build metadata，预发布版按 semver 规则排序；非法 tag 与损坏 JSON 均给出可读错误。
  - 按当前 OS / 架构推荐资产：Windows x64 `.exe` → `.msi` → `.zip`；Windows arm64 同序；macOS `.dmg` → `.tar.gz`（含 universal 单候选回退）；Linux `.AppImage` → `.deb` → `.tar.gz`。无匹配时仍报告新版本。
  - Settings 新增「关于与更新」卡片：当前版本、一键检查 / 取消、新版本摘要、推荐资产、前往下载页；离线失败给出友好提示且不破坏页面其他状态。
  - `open_external_url` 双重校验：仅 `https://`、无凭据、无控制字符，且主机必须是 `github.com` 或其子域；随后交给平台隔离的打开函数（Windows 以单个 argv 传给 `explorer.exe`，不做 shell 解析）。
  - `plan/RELEASE_SIGNING.md`：记录未来启用 Tauri Updater 签名热更新的密钥生成、GitHub Secrets、`latest.json`、CI 注入与验收清单；明确 `v0.3.0` **未**启用静默自动更新。
- **构建工具页**：原 Maven 页面升级为 `Build tools` 双 Tab（Maven / Gradle），侧边栏仍为 6 项。
- **双语文档**：`README.md`（简体中文）与新增 `README_EN.md`（English），架构图、离线门禁、测试规模、安全边界两版对齐。
- **新增测试**：Gradle 9 项、Updater 8 项、配置语言兼容与托盘映射 5 项、Node i18n 词典一致性 8 项。

### 变更

- 左侧导航 `Page` 值由 `"maven"` 改为 `"buildtools"`，页面标题随语言切换。
- 全项目版本统一为 `0.3.0`（根 `Cargo.toml`、`Cargo.lock`、`package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src/App.tsx` 版本徽标）。
- 测试基线从 96 项 Rust + 6 项 Node 增长到 **118 项 Rust + 14 项 Node**；既有测试**未修改、未放宽、未 `#[ignore]`**。

### 兼容性

- `config.json` 的 `schema_version` 仍为 `1`。新增 `language` 字段带 `#[serde(default)]`，`v0.1.0` / `v0.2.0` 的配置可直接启动并自动补默认值（`system`），无需迁移或手工编辑。
- `settings` 的 `language` 同样带 `#[serde(default)]`，并纳入保存失败时的回滚，避免部分字段回滚不一致。
- 新增**唯一**外部 crate：`semver = "1"`（`1.0.28`，本地 Cargo 缓存已存在，仅由 `downloads` feature 启用）；未新增任何 npm 依赖。`cargo check -p jdeck-core --no-default-features --offline --locked` 仍通过，Shim 依赖树不变。

### 安全

- Gradle 脚本仅在 `<GRADLE_USER_HOME 或 ~/.gradle>/init.d/` 写入单个带托管标记的文件；不改项目构建文件、不改 Gradle 版本、不下载依赖。
- 更新检查**不下载、不替换、不静默安装**任何东西；仅打开 `https://github.com` 系链接。
- 所有会写盘的测试只使用临时目录与显式 Gradle home，**未读写真实 `~/.gradle`、`~/.m2`、`HKLM` 或用户终端 Profile**。

### 已知范围说明

- `doctor.rs` 返回的体检标题与详情属 Rust 侧运行时文案，本版未纳入翻译（`V0_3_PLAN.md` 范围为前端硬编码中文与原生托盘）；英文界面下该部分仍显示中文。

### 交付产物（Windows x64）

| 产物 | 路径 |
| :--- | :--- |
| 便携 ZIP | `output/portable/JDeck_0.3.0_x86_64-pc-windows-msvc_portable_<hash>.zip` |
| NSIS 安装包 | `target/release/bundle/nsis/JDeck_0.3.0_x64-setup.exe` |
| MSI 安装包 | `target/release/bundle/msi/JDeck_0.3.0_x64_en-US.msi` |

摘要见 `output/v0.3.0-windows-SHA256SUMS.txt`。

---

## [0.2.0] - 2026-12-09

> 项目级环境绑定、CMD / PowerShell 双终端接入、Maven 管家、伴生 CLI 与 Windows 全套交付包。

### 新增

- **项目级环境绑定（Projects）**（`crates/jdeck-core/src/projects.rs`）
  - 识别 Maven `pom.xml`（`maven.compiler.source` / `java.version`，含属性引用）与 Gradle `build.gradle`（toolchain / `sourceCompatibility`），以及 `.java-version` / `.jdeck.json`。
  - 版本归一化（如 `1.8` → `8`）；项目状态分为 `matched` / `mismatch` / `missing_jdk`。
  - 绑定默认只写 `config.json`，路径规范化且幂等去重；可选写入 JDK 主版本 `.java-version`（显式要求时才动项目文件）。已有不同版本文件或 `.jdeck.json` 时保留并报错；解绑清理前比较内容，删除前备份到隔离 home 的 `backups/`。
  - 前端 Projects 页面支持目录选择、推荐版本一键对齐、缺失主版本跳转下载中心预选，具备 loading / empty / error / retry 与防重复操作。
- **Windows PowerShell 全终端接入**（`crates/jdeck-core/src/terminal/powershell_profile.rs`）
  - 同时管理 Windows PowerShell 5.1 与 PowerShell 7+ 用户 Profile，以标记块幂等前置 `<JDECK_HOME>/shims`；保留 UTF-8 BOM 与块外内容。
  - 安装前写 `backups/ps-profile-*.json` 并维护 `ps-integration-receipt.json`，Profile 采用同目录临时文件原子替换。
  - 卸载按 before / after / 当前内容比较：未变时精确恢复；存在块外后续编辑时仅剥除 JDeck 块；损坏或意外变化则停止覆盖。重复安装 / 卸载均幂等。
- **单实例主窗口唤起**：二次启动时通过已缓存 `windows-sys` 查找标题为 JDeck 的既有窗口，排除自身 PID，恢复并置前；新进程以退出码 0 退出。
- **Maven 镜像源管家**（`crates/jdeck-core/src/maven.rs`）
  - 探测 `mvn`、`settings.xml`、镜像与 `localRepository`，统计仓库体积。
  - 官方 / 阿里云 / 腾讯云 / 华为云切换采用标记块与精准文本替换，保留 `servers` / `profiles` / `proxies`、未知 mirror、注释与 CDATA；修改幂等，恢复执行 compare-before-restore，原缺失文件也可安全恢复。
  - 前端 Maven 页面提供镜像、仓库路径、体积、`mvn` 状态、备份列表与确认恢复。
- **伴生 CLI**（`crates/jdeck-cli`）
  - 零外部参数解析依赖，提供 `--version` / `--help` / `ls` / `list` / `current` / `use` / `local [--file]` / `projects` / `doctor`；与 GUI 共享同一配置与文件锁，可安全并发。
  - `ls` / `list` 同时标注全局当前与当前目录实际生效项；`doctor` 保持严格只读。
  - 6 个真实二进制集成测试覆盖全部子命令与错误退出码。
- **构建工具页**（当时的 Maven 单页）：镜像、仓库、备份三块信息与操作。
- **发布前独立审查修复**：生产 Tauri 无扩展名 `jdeck-cli` 资源部署探测、解绑配置提交失败时恢复已删除版本文件、PowerShell 多 Profile 或 receipt 写入失败时逆序原子回滚、阿里云预设统一为 `repository/public`（仍识别旧 central 配置）、Windows `Shims` 大小写识别、Maven / Gradle 混合项目来源优先级。

### 变更

- Shim 部署自动识别相邻 `jdeck-cli(.exe)`，以同一 staging 原子事务安装为 `jdeck(.exe)`；manifest 增 `serde default` 的 CLI 标记，未知文件防护保留。`prepare-shim`、Tauri resources、便携包与 `verify-bundle` 均覆盖 CLI。
- 全项目版本统一为 `0.2.0`；README 更新 M6–M8 能力与使用边界。
- 测试基线从 48 项 Rust + 6 项 Node 增长到 **96 项 Rust + 6 项 Node**。

### 兼容性

- `config.json` 的 `schema_version` 保持 `1`，新增项目绑定与 CLI 相关字段均带 `#[serde(default)]`，`v0.1.0` 配置可直接升级。
- 未新增外部 crate，`cargo check -p jdeck-core --no-default-features` 门禁持续通过。

### 安全

- Maven 只替换 JDeck 标记的 `mirror` 与 `localRepository`，恢复前确认文件仍与备份后的状态一致，拒绝覆盖后续用户修改。
- 测试只使用临时目录与隔离注册表键，**未写真实 PowerShell Profile、Maven settings 或系统 HKLM**。

### 交付产物（Windows x64）

| 产物 | 大小（字节） | SHA-256 |
| :--- | ---: | :--- |
| `JDeck_0.2.0_x86_64-pc-windows-msvc_portable_e12135eac4cd.zip` | 2,995,734 | `e6ff6b41eb826ea46cdc61fc4ef754e9af992237b81d9337b09070d468c0037f` |
| `JDeck_0.2.0_x64-setup.exe` | 2,043,670 | `4bbeb5270369ec5985d089b0097f77ac9989be9c8260d3e0eecd156470f0c88e` |
| `JDeck_0.2.0_x64_en-US.msi` | 3,358,720 | `cca1f5d154a4a20e6845cc17ec6a98a727972aa5a301ba4bb299fa808bcba60c` |

---

## [0.1.0] - 2026-12-01

> MVP 核心闭环：本地 JDK 管理、原生 Shim 热切换、在线 JDK 商店与环境体检。

### 新增

- **工程脚手架**：Tauri v2 + React + TypeScript + Cargo Workspace 分层（`crates/jdeck-core` / `crates/jdeck-shim` / `crates/jdeck-cli` / `src-tauri`）。
- **配置管理**：`~/.jdeck/config.json`（`schema_version: 1`），原子写入 + 文件锁，`JDECK_HOME` 支持绝对路径隔离。
- **本地 JDK 扫描（Installed）**：优先读取 `release` 文件，兜底执行 `java -version`，解析精确版本、厂商与架构；支持手动选择目录导入（含 macOS `.jdk/Contents/Home`）、打开所在文件夹、复制 `JAVA_HOME`、删除托管 JDK。
- **原生 Shim 热切换引擎（M2）**
  - `jdeck-shim` 转发 Java 工具，保留参数、二进制标准流、退出码与子进程 `JAVA_HOME`。
  - 自动初始化 `~/.jdeck/shims` 与用户级 PATH 注入，`current` Junction（Windows）/ symlink（macOS）同步，切换后广播 `WM_SETTINGCHANGE`。
  - 已打开的终端无需重启，切换后 `java -version` 即输出新版本。
- **核心 UI 与托盘（M3）**：Installed / Settings 页面、系统托盘快速切换、暗黑 / 浅色 / 跟随系统主题。
- **在线 JDK 商店（Download，M4）**
  - 接入 Foojay Disco API v3，按主版本（8 / 11 / 17 / 21 / 25）与发行商（Temurin / GraalVM / Corretto / Zulu / Microsoft / Liberica）、LTS 筛选。
  - HTTP / SOCKS5 代理配置；流式下载 + 实时进度事件 + 取消；SHA-256 完整性校验；系统 `bsdtar` 安全解压（拒绝目录穿越与越界链接）后原子登记。
  - 同一时间最多两个并发下载；关闭到托盘时下载继续，退出应用会取消任务并清理暂存文件。
- **环境体检中心（Doctor，M4）**：检测 `shims` 是否在 PATH 最前、Oracle `javapath` 抢占、多个旧 JDK 路径覆盖、`java` 与 `javac` 来源是否一致、macOS Shell 硬编码 `JAVA_HOME`；可自动修复项提供一键修复，其余给出清晰指引，用户环境变更支持备份回退。
- **发布（M5）**：Windows NSIS / MSI 安装包、便携 ZIP、GitHub Actions 跨平台工作流、README 与架构图。

### 变更

- 测试基线 **48 项 Rust + 6 项 Node**，全部通过、0 ignored。

### 兼容性

- 首个公开版本，无升级路径约束。

### 安全

- 下载通过系统 TLS 校验，禁止 HTTP 降级；未提供可信 SHA-256 的包停止安装。
- 删除导入项只移除登记；删除托管项要求匹配安装归属记录、受控存储路径与 JDK ID；当前启用或项目绑定的 JDK 无法删除。
- 未修改真实用户 `PATH`、`JAVA_HOME` 或系统注册表；验收写入均在隔离目录或隔离 HKCU 测试键中完成。

### 交付产物（Windows x64）

| 产物 | 大小（字节） | SHA-256 |
| :--- | ---: | :--- |
| `JDeck_0.1.0_x64-setup.exe` | 1,830,054 | `c71cbb979f7ac5af46c5de10c9128726d46705ded85af48f63903aa0e024d1e1` |
| `JDeck_0.1.0_x64_en-US.msi` | 2,830,336 | `f13cee1bc1c22350d82ddee6dfa0f18122698b20b3dedc07b6c5ca7d9a3316b0` |

### 当时未完成的验收项（如实记录）

- macOS（arm64 / Intel / universal）与 Windows arm64 的原生构建未在对应 runner 上实机执行。
- 远程 GitHub Actions 未推送触发，CI 产物未核验。
- 签名证书与 Apple notarization 未配置，产物为未签名构建。

---

## 升级说明

| 从 | 到 | 需要做的事 |
| :--- | :--- | :--- |
| `v0.1.0` | `v0.2.0` | 无。`schema_version` 仍为 1，新字段自动补默认值；如需 PowerShell 接入，在新版 Terminal 页面点一次安装。 |
| `v0.2.0` | `v0.3.0` | 无。`config.json` 可直接复用，`language` 自动补为 `system`；如需 Gradle 镜像，在 Build tools → Gradle 选择一次预设。 |
| `v0.3.0` | `v0.4.0` | 无。`config.json` 可直接复用，`mavens` / `active_maven_id` / `mavens_dir` 与项目 `maven_id` 自动补默认值；如需 `mvn` 转发，在设置页重新安装一次 Shim 以部署新的 `mvn` 入口。 |
| `v0.1.0` – `v0.2.0` | `v0.4.0` | 跨多级升级同样无需迁移；建议升级后运行一次 Doctor 复核环境，并重新安装 Shim 以启用 `mvn`。 |

降级：`v0.4.0` 写出的 `config.json` 仍是 `schema_version: 1`，新增的 Maven 字段会被旧版本忽略，可安全回退（回退后 `mvn` 转发不可用）。

## 未发布 / 计划中

- 启用 Tauri Updater 签名静默热更新（密钥与 CI 步骤已设计，见 [`plan/RELEASE_SIGNING.md`](plan/RELEASE_SIGNING.md)）。
- Doctor 运行时检查文案的多语言支持。
- macOS 与 Windows arm64 的实机原生构建验收。
