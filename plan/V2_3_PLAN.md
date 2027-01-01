# JDeck v2.3.0 十二项功能迭代规划与技术设计文档

> **版本目标**：`2.3.0`（CLI `current`/`maven current`/`gradle current` `--json` + `projects tag`/`--tag` + 快照 `alias`/`note` 与剪贴板导入导出 + Installed 搜索筛选与汇总 + Doctor 状态筛选 + 备份管家自定义 `keep` 策略与预览 + Settings 代理连通性测试 + 进程雷达线程快照检索与 `dumps/` 直达 + 命令面板检索与快捷动作补齐 + Projects 漂移汇总与快捷命令复制 + 自动化测试与 i18n + 全量 9 项离线门禁）  
> **前置基线**：`v2.2.0`（`M63`–`M66` 全绿、`clippy` 零警告）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`（仅 `#[serde(default)]` 向后兼容）；零新增未缓存外部 crate 或 npm 包；`jdeck-shim` 保持极简边界（`cargo check -p jdeck-core --no-default-features`）；中英双语 100% Key 对齐；无后台守护进程。

---

## 十二项功能清单（M67 → M70）

### M67 · CLI 机器可读全闭环与元数据对称

1. **`current` / `maven current` / `gradle current` 支持 `--json`**（`crates/jdeck-cli/src/jdk.rs`、`tools.rs`、`main.rs`）：统一新增 `--json` 输出 `id` / `version` / `source` / `home`（JDK 含 `major` 与 `alias`），实现只读 CLI 100% 机器可读。
2. **CLI `projects tag` 与 `projects --tag` 过滤**（`crates/jdeck-core/src/projects.rs`、`crates/jdeck-cli/src/jdk.rs`、`main.rs`）：新增 `jdeck-cli projects tag <path|name> <tag|--clear>` 与 `jdeck-cli projects --tag <tag> [--json]`，与桌面端 `Project.tag` 对齐。
3. **环境快照纳入 `Jdk.alias` / `note` 与文本粘贴导入**（`crates/jdeck-core/src/snapshot.rs`、`src/pages/Settings.tsx`）：在严格脱敏白名单前提下为 `SnapshotJdk` 增加 `#[serde(default)] alias` / `note`（不含任何本机路径、用户名或凭据）；Settings 增加「复制快照 JSON」与「粘贴 JSON 预览」。

### M68 · 桌面端高频体验与诊断可操作性

4. **Installed 页面搜索、筛选与磁盘占用汇总条**（`src/pages/Installed.tsx`）：顶部显示已登记总数、LTS 数量与合计 `size_bytes`，支持按名称 / 版本 / 厂商 / ID / 别名 / 备注实时搜索及厂商筛选。
5. **Doctor 检查项状态筛选栏**（`src/pages/Doctor.tsx`）：支持 `全部 / 警告与错误 / 已通过` 过滤模式，点击顶部健康分布徽章即可切换；导出报告始终包含全量检查项。
6. **统一备份管家自定义 `keep` 策略、预览与清单展开**（`src-tauri/src/commands/system.rs`、`src/pages/Settings.tsx`）：支持选择保留 `5 / 10 / 20 / 50` 份，执行清理前先 `dry_run` 预览将删除份数与可释放空间，并支持展开查看 `BackupEntry` 清单。

### M69 · 效率工具、网络诊断与键盘流

7. **Settings 网络代理一键连通性测试**（`crates/jdeck-core/src/transport.rs`、`src-tauri/src/commands/system.rs`、`src/pages/Settings.tsx`）：复用系统 `curl`（零新依赖），按需只读探测 HTTPS 连通状态与耗时。
8. **JVM 进程雷达：线程快照关键词检索与 `dumps/` 目录直达**（`src/pages/Processes.tsx`）：在 `DumpView` 弹窗内增加关键词搜索、命中计数与 `DEADLOCK` / `BLOCKED` / `WAITING` 快捷过滤，并增加「打开 `dumps/` 目录」按钮。
9. **全局命令面板（`Ctrl/Cmd+K`）检索与动作补齐**（`src/components/CommandPalette.tsx`）：JDK 搜索补入 `note`，项目搜索补入 `tag`；新增切换主题、切换语言、打开 `dumps/` 目录与复制脱敏快照 JSON 动作。
10. **Projects 漂移汇总与终端快捷命令复制**（`src/pages/Projects.tsx`）：提供可折叠「漂移汇总」视图（聚合目录缺失、JDK 不一致与 `.jdeck.json` 差异），每个项目行增加复制 `cd "<path>" && jdeck-cli current` 快捷按钮。

### M70 · 测试覆盖、双语一致性与 `v2.3.0` 门禁收口

11. **自动化测试与 i18n 同步**：补齐 `current --json`、`maven current --json`、`gradle current --json`、`projects tag`/`--tag`、`SnapshotJdk` 向后兼容反序列化、`backups` 自定义 `keep` 预览裁剪及代理测试 URL 校验测试；同步 `zh-CN.ts` / `en-US.ts`。
12. **版本统一与全量 9 项离线门禁**：统一全仓版本号至 `2.3.0`（`npm run check:versions` 通过），更新 `CHANGELOG.md`、`README.md`、`README_EN.md`、`plan/PROGRESS.md`，跑通 `scripts/verify-all.ps1` 全量离线门禁。
