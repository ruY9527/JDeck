# JDeck v2.1.0 十项功能迭代规划与技术设计文档

> **版本目标**：`2.1.0`（项目筛选与漂移巡检 + Doctor 报告复制 + JDK 别名/备注 + 进程雷达统计与快捷复制 + BuildTools 镜像速览 + 统一备份管家 + 数据目录直达 + 全局快捷键 `Ctrl/Cmd+1..7` + 单元测试与全量门禁）  
> **前置基线**：`v2.0.0`（commit `8b69b5f` / tag `v2.0.0`，**157 Rust + 28 Node 全绿**）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`；零未缓存外部 crate 或 npm 包；`JAVA_TOOLS` 13 项 / `SHIM_TOOLS` 15 项不变；中英双语 100% Key 对齐；无后台守护进程。

---

## 十项功能清单（M59 → M62）

### M59 · 项目与诊断效率提升
1. **项目列表搜索与状态筛选**（`src/pages/Projects.tsx`）：按名称 / 路径实时搜索，状态标签（`全部` / `已匹配` / `不一致` / `缺少 JDK`）。
2. **项目漂移巡检 `jdeck-cli projects --drift`**（`crates/jdeck-core/src/projects.rs` + `crates/jdeck-cli/src/jdk.rs`）：对比推荐版本、`.jdeck.json` / `.sdkmanrc`、Wrapper 与本地绑定，输出漂移清单。
3. **Doctor 一键复制诊断报告（Markdown / JSON）**（`src/pages/Doctor.tsx`）：顶部增加「复制 Markdown 报告」与「复制 JSON 报告」按钮。

### M60 · JDK 个性化与进程雷达增强
4. **JDK 别名与备注**（`model.rs` / `selection.rs` / `commands/jdk.rs` / `Installed.tsx`）：`Jdk` 新增 `#[serde(default)] alias` 与 `note`，`selection::selected` 支持按别名匹配，`jdeck-cli use <alias>` 可用。
5. **JVM 进程雷达：汇总统计栏与快捷复制**（`src/pages/Processes.tsx`）：顶部显示 JVM 总数与总 RSS 内存，每行支持一键复制 PID / 端口，展示 `xmx` / `xms` / `profile` / `server_port` 徽章。
6. **Build Tools 顶部双镜像状态速览**（`src/pages/BuildTools.tsx`）：在 Tab 头部直接展示 Maven 与 Gradle 当前生效的镜像预设徽章。

### M61 · 数据目录、备份管家与快捷键
7. **统一备份总览与安全清理**（`crates/jdeck-core/src/backups.rs` + `jdeck-cli backups` + `Settings.tsx`）：只读汇总 `<JDECK_HOME>/backups/` 数量与总占用，支持保留最近 `N` 份的安全裁剪（CLI 默认预览，删除须 `--yes`）。
8. **Settings 快捷打开数据目录**（`src/pages/Settings.tsx` + `src-tauri/src/commands/system.rs`）：一键打开 `JDECK_HOME`、`backups/`、`dumps/` 目录。
9. **全局快捷键 `Ctrl/Cmd+1..7` 与命令面板扩充**（`src/App.tsx` + `src/components/CommandPalette.tsx`）：`Ctrl/Cmd+1..7` 直达 7 个主页面；命令面板增加「打开 `JDECK_HOME`」「复制 Doctor 报告」及 JDK 别名关键词匹配。

### M62 · 测试补充与全量门禁
10. **新功能单元测试 + 全量 9 项门禁**：覆盖 `Jdk.alias` 解析、`backups` 统计/裁剪、`projects --drift` 判定，统一版本至 `2.1.0`，跑通 `scripts/verify-all.ps1`。
