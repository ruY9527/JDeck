# JDeck v2.6.0 二十项功能迭代规划与技术设计文档

> **版本目标**：`2.6.0`（`M80` → `M85`，共 20 项闭环功能）  
> **前置基线**：`v2.5.0`（commit `4c68d23`）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`；零新增未缓存外部 crate 或 npm 包；`jdeck-shim` 维持极简边界（`cargo check -p jdeck-core --no-default-features`）；中英双语 100% Key 对齐；无后台守护进程。

---

## 二十项功能清单（M80 → M85）

### M80 · CLI 脚本化与 Prompt 集成闭环（5 项）

1. **`jdeck-cli projects show <path|name> [--json]`**：查看单个项目的完整绑定详情、推荐版本、Wrapper、标签与漂移信息。
2. **`jdeck-cli status --compact`**：单行紧凑状态摘要（`java=... mvn=... grd=...`），适合终端 Prompt / Starship。
3. **`jdeck-cli jdk|maven|gradle path <selector>`**：纯路径输出，方便脚本内嵌 `$(jdeck-cli jdk path 21)`。
4. **`jdeck-cli env --json`**：机器可读输出 `JAVA_HOME`、`M2_HOME`、`MAVEN_HOME`、`GRADLE_HOME`、`SHIMS_DIR`。
5. **`jdeck-cli doctor --summary` 与 `maven|gradle mirror --json`**：精简体检得分与计数，以及镜像状态 JSON 输出。

### M81 · Installed 与 BuildTools 管理效率闭环（6 项）

6. **Installed 来源（全部/托管/导入）与 LTS 叠加筛选**（`src/pages/Installed.tsx`）。
7. **Installed 快捷复制 `jdeck-cli use` 命令**（`src/pages/Installed.tsx`）。
8. **Maven / Gradle 列表搜索与排序（默认/版本降序/体积降序）**（`src/pages/Maven.tsx`、`src/pages/Gradle.tsx`）。
9. **Maven / Gradle 快捷复制 `M2_HOME` / `GRADLE_HOME` 与 `use` 命令**（`src/pages/Maven.tsx`、`src/pages/Gradle.tsx`）。
10. **Maven / Gradle 搜索一键清空与选中状态提示**（`src/pages/Maven.tsx`、`src/pages/Gradle.tsx`）。
11. **Download 架构筛选（全部/x64/aarch64）与匹配数量汇总条**（`src/pages/Download.tsx`）。

### M82 · Projects 多维筛选与团队协作闭环（3 项）

12. **Projects 构建系统筛选（全部/Maven/Gradle/未知）**（`src/pages/Projects.tsx`）。
13. **Projects 「无标签」快捷筛选与一键清空筛选**（`src/pages/Projects.tsx`）。
14. **Projects 一键复制全部项目清单（Markdown / JSON）**（`src/pages/Projects.tsx`）。

### M83 · Doctor 诊断与 CLI 修复闭环（2 项）

15. **Doctor「仅看可自动修复项」筛选开关**（`src/pages/Doctor.tsx`）。
16. **Doctor 复制无 GUI 修复命令清单**（`src/pages/Doctor.tsx`）。

### M84 · Processes 内存与线程快照排查闭环（2 项）

17. **JVM 进程雷达：内存阈值筛选（全部/≥256MB/≥512MB/≥1GB）**（`src/pages/Processes.tsx`）。
18. **线程快照弹窗：「仅看线程头行」切换与「复制命中行」**（`src/pages/Processes.tsx`）。

### M85 · Settings、命令面板与 `v2.6.0` 门禁闭环（2 项）

19. **Settings 补齐「复制 `config.json` 路径」按钮；CommandPalette 新增「打开 `backups/`」「打开下载中心」「复制 `jdeck-cli status --compact`」**（`src/pages/Settings.tsx`、`src/components/CommandPalette.tsx`）。
20. **自动化测试、双语词典对齐与 `v2.6.0` 全量门禁**：新增 CLI `projects show --json`、`status --compact`、`jdk path`、`env --json` 测试；同步 `zh-CN.ts` / `en-US.ts`；统一全仓 6 处版本号至 `2.6.0` 并更新 `CHANGELOG.md`、`packaging/homebrew/jdeck.rb`。
