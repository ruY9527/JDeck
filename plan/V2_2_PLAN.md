# JDeck v2.2.0 十项功能迭代规划与技术设计文档

> **版本目标**：`2.2.0`（JDK 别名/备注编辑 UI + CLI `jdk alias`/`note` + 统一备份管家桌面端卡片 + 项目分组标签 + Projects 状态汇总条 + 进程雷达导出 JSON & `-Xms`/`server.port` + Download 筛选排序 + Doctor 健康分布条 + CLI `status --json`/`backups --json` + 全量测试门禁）  
> **前置基线**：`v2.1.0`（commit `a82df7e`，**159 Rust + 28 Node 全绿、clippy 零警告**）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`；零未缓存外部依赖；中英双语 100% Key 对齐；无后台守护进程。

---

## 十项功能清单（M63 → M66）

### M63 · JDK 元数据管理与备份管家上桌面
1. **JDK 别名与备注编辑 UI**（`management.rs` + `commands/jdk.rs` + `Installed.tsx`）：新增 `update_jdk_meta`，支持内联设置/清空 `alias` 与 `note`。
2. **CLI `jdk alias` / `jdk note` & `ls` 别名展示**：支持无 GUI 编辑并展示 `alias=...`。
3. **统一备份总览与安全裁剪桌面端卡片**（`commands/system.rs` + `Settings.tsx`）：展示备份份数/总占用并提供「保留最近 10 份」二次确认清理。

### M64 · 项目分组标签、汇总条与进程雷达增强
4. **项目分组标签 `Project.tag`**（`model.rs` + `projects.rs` + `commands/projects.rs` + `Projects.tsx`）：`#[serde(default)] tag: Option<String>`，支持按标签筛选与快捷编辑。
5. **Projects 状态汇总条**（`Projects.tsx`）：顶部显示 `matched / mismatch / missing_jdk` 数量统计。
6. **JVM 进程雷达导出 JSON 与 `-Xms` / `server.port` 徽章**（`Processes.tsx`）：顶部新增「复制 JSON」按钮，行内补充 `-Xms` 与 `server.port` 徽章。

### M65 · 下载中心、Doctor 与 CLI JSON 收口
7. **Download 关键词筛选与体积排序**（`Download.tsx`）：实时过滤与默认/最小体积排序。
8. **Doctor 顶部健康分布摘要条**（`Doctor.tsx`）：评分旁展示 `通过 / 警告 / 错误` 计数与水平健康条。
9. **CLI `status --json` 与 `backups --json`**（`snapshot_cmd.rs` + `main.rs`）：实现只读 CLI 100% JSON 化。

### M66 · 自动化测试与全量门禁
10. **新功能测试 + 全量 9 项门禁**：覆盖 `update_jdk_meta`、`Project.tag` 兼容、`status --json`、`backups --json`，统一版本至 `2.2.0` 并通过 `scripts/verify-all.ps1`。
