# JDeck v2.4.0 十二项功能迭代规划与技术设计文档

> **版本目标**：`2.4.0`（`MavenInstall` / `GradleInstall` 元数据 `alias` / `note` 对称 + CLI `maven`/`gradle alias`/`note` + 桌面端编辑 UI 与命令面板补齐 + Download 免费商用筛选/三态排序/并发状态条 + Projects 批量对齐预览 + Doctor 一键修复全部可修复项 + CLI `snapshot export --out` / `snapshot diff` + CLI `doctor --fix [--yes]` + 进程雷达监听端口筛选与 `jcmd` 快捷复制 + Settings 磁盘占用总览卡片 + 自动化测试与 i18n + 分发清单同步与 9 项离线门禁）  
> **前置基线**：`v2.3.0`（commit `6b108e8`）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`（新字段仅用 `#[serde(default)]`）；零新增未缓存外部 crate 或 npm 包；`jdeck-shim` 维持极简边界（`cargo check -p jdeck-core --no-default-features`）；中英双语 100% Key 对齐；无后台守护进程。

---

## 十二项功能清单（M71 → M74）

### M71 · 工具链元数据对称与检索对齐

1. **`MavenInstall` / `GradleInstall` 后端补齐 `alias` / `note`**（`model.rs`、`maven/install.rs`、`gradle/install.rs`、`selection.rs`）：新增 `#[serde(default)] alias` / `note`，实现 `update_maven_meta` / `update_gradle_meta`（别名唯一性校验）及按别名匹配。
2. **CLI `maven alias`/`note` 与 `gradle alias`/`note`**（`crates/jdeck-cli/src/tools.rs`、`main.rs`）：与 `jdk alias`/`note` 对称，`maven ls` / `gradle ls` 输出 `alias=...`，`use <alias>` 可用。
3. **桌面端 Maven / Gradle 别名备注编辑 UI 与命令面板补齐**（`src/pages/Maven.tsx`、`Gradle.tsx`、`CommandPalette.tsx`、`src-tauri/src/commands/maven.rs`、`gradle.rs`）：增加内联编辑表单与别名徽章，命令面板关键词补入 `alias` / `note`。

### M72 · 下载中心、批量对齐与一键修复

4. **Download 免费商用筛选、三态排序与并发槽位状态条**（`src/pages/Download.tsx`）：增加「仅看可免费商用」切换、`默认 / 体积最小 / 体积最大` 排序及 `进行中 X / 2` 并发提示条。
5. **Projects 批量「按推荐版本对齐」（预览 → 确认）**（`src/pages/Projects.tsx`）：聚合可自动匹配推荐 JDK 的 `mismatch` 项目，弹窗预览变更后确认执行并汇总结果。
6. **Doctor 一键修复全部可自动修复项（`Fix All`）**（`src/pages/Doctor.tsx`）：按顺序调用 `doctorFix` 执行带备份事务的修复，并显示修复前后得分对比。

### M73 · CLI 协作、进程诊断与磁盘空间总览

7. **CLI `snapshot export --out <file> [--force]` 与 `snapshot diff <file>`**（`crates/jdeck-cli/src/snapshot_cmd.rs`、`main.rs`）：支持脱敏导出至文件（默认拒绝覆盖）与只读差异摘要。
8. **CLI `doctor --fix [--yes]`**（`crates/jdeck-cli/src/jdk.rs`、`main.rs`）：无 GUI 环境下默认预览可修复项，加 `--yes` 按顺序自动修复并重新输出体检得分。
9. **JVM 进程雷达：仅看监听端口筛选与诊断命令快捷复制**（`src/pages/Processes.tsx`）：增加「仅看监听端口」切换与复制 `jcmd <pid> VM.flags` 按钮。
10. **Settings 存储与缓存总览卡片（`Disk Usage`）**（`src/pages/Settings.tsx`）：按需汇总 JDK / Maven / Gradle / 备份目录体积并展示可视化占比条。

### M74 · 测试覆盖、分发清单同步与 `v2.4.0` 门禁

11. **自动化测试与双语词典对齐**：补齐 `MavenInstall` / `GradleInstall` `alias`/`note` 单元测试及 CLI 集成测试；同步 `zh-CN.ts` / `en-US.ts` 保持 100% Key 对齐。
12. **分发清单同步、文档归档与全量离线门禁**：统一全仓 6 处版本号至 `2.4.0`，同步 `packaging/scoop/jdeck.json`、`packaging/winget/ruY9527.JDeck.yaml`、`packaging/homebrew/jdeck.rb` 与 `CHANGELOG.md`。
