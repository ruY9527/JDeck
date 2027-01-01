# JDeck v2.5.0 十六项闭环功能迭代规划与技术设计文档

> **版本目标**：`2.5.0`（5 条完整闭环，16 项功能：`M75` → `M79`）  
> **前置基线**：`v2.4.0`（commit `cd79212`）。  
> **工程红线**：`config.json` 保持 `schema_version = 1`（新字段仅用 `#[serde(default)]`）；零新增未缓存外部 crate 或 npm 包；`jdeck-shim` 保持极简边界（`cargo check -p jdeck-core --no-default-features`）；中英双语 100% Key 对齐；无后台守护进程。

---

## 五条闭环 · 十六项功能（M75 → M79）

### M75 · 闭环 A：工具链元数据（`alias` / `note`）跨端与跨机迁移全闭环

1. **`SnapshotMaven` / `SnapshotGradle` 补齐 `alias` / `note`**（`crates/jdeck-core/src/snapshot.rs`）：新增 `#[serde(default)] alias` / `note`，保持 `deny_unknown_fields` 且向后兼容旧快照，零路径/凭据泄露。
2. **`apply_snapshot` 可选回写 `alias` / `note`（`apply_metadata`）**（`snapshot.rs`、`src/lib/types.ts`、`src/lib/ipc.ts`、`src/pages/Settings.tsx`）：新增「同步别名与备注」选项，换机导入后自动回写匹配版本元数据（别名冲突跳过并写入 `skipped`）。
3. **`maven current --json` / `gradle current --json` 补齐 `alias` 字段**（`crates/jdeck-cli/src/tools.rs`）：与 `jdeck-cli current --json` 结构 100% 对称。
4. **CLI `jdk show` / `maven show` / `gradle show <selector> [--json]`**（`crates/jdeck-cli/src/jdk.rs`、`tools.rs`、`main.rs`）：输出完整元数据（含引用该项目列表）以闭环 CRUD 查询。

### M76 · 闭环 B：引用感知与安全操作语义闭环

5. **Installed JDK 卡片显示「被 N 个项目引用」徽章与展开详情**（`src/pages/Installed.tsx`）：解释禁用删除的原因。
6. **Maven / Gradle 卡片显示「被 N 个项目引用」徽章**（`src/pages/Maven.tsx`、`src/pages/Gradle.tsx`）：与 Installed 对称。
7. **Projects 解绑项目增加二次确认弹窗**（`src/pages/Projects.tsx`）：统一采用 `alertdialog` 二次确认。
8. **Doctor 不可自动修复项增加上下文跳转按钮**（`src/pages/Doctor.tsx`）：按检查项跳转到 `projects` / `buildtools` / `settings`。

### M77 · 闭环 C：项目治理与 `.jdeck.json` 协作闭环

9. **Projects 列表排序选择器**（`src/pages/Projects.tsx`）：支持 `默认 / 名称 / 状态 / 推荐版本 / 标签`。
10. **Projects 批量标签操作**（`src/pages/Projects.tsx`）：为当前筛选出的项目批量设置/清空 `tag`。
11. **Projects 导出 `.jdeck.json` 预览与覆盖确认**（`src/pages/Projects.tsx`）：写入前预览 JSON 内容，已存在时二次确认 `force` 覆盖。

### M78 · 闭环 D：检索、下载、备份与进程诊断闭环

12. **Installed 列表排序选择器**（`src/pages/Installed.tsx`）：支持 `默认 / 版本降序 / 体积降序 / 别名`。
13. **Download「隐藏已安装」开关 + 归档格式筛选 + 失败任务一键重试**（`src/pages/Download.tsx`）。
14. **统一备份管家按来源筛选与 CLI `backups --kind`**（`crates/jdeck-core/src/backups.rs`、`crates/jdeck-cli/src/main.rs`、`src/pages/Settings.tsx`）：按文件名前缀分类 `env` / `maven` / `gradle` / `other`。
15. **JVM 进程雷达：自动刷新间隔选择（`5s / 10s / 30s`）+ 点击 `server.port` 复制 `http://localhost:<port>`**（`src/pages/Processes.tsx`）。

### M79 · 闭环 E：测试、双语与版本门禁闭环

16. **自动化测试、双语词典与 `v2.5.0` 全量门禁**：补齐 `SnapshotMaven`/`SnapshotGradle` `alias`/`note` 与 `apply_metadata`、`backups` 分类、`show --json` 测试；同步 `zh-CN.ts` / `en-US.ts`；全仓版本升至 `2.5.0` 并更新 `CHANGELOG.md`、`packaging/homebrew/jdeck.rb`。
