# JDeck v1.4.0 迭代规划与技术设计文档

> **版本目标**：`1.4.0`（工程质量与键盘流收尾：版本一致性自动校验 + 命令面板对齐 + `maven/backup.rs` 拆分 + `plan/PROGRESS.md` 同步）  
> **前置基线**：`v1.3.0`（commit `66882ba`）已完成 `MirrorBenchmark.tsx` 接入 Maven / Gradle 面板、进程雷达按内存降序排序及 Projects 一键按 `.jdeck.json` 对齐。  
> **核心定位**：不堆砌冗余功能，专注消除版本号漂移风险、收尾 `maven/mod.rs` 代码规模、完善 `Ctrl/Cmd+K` 命令面板覆盖面并补齐 `plan/PROGRESS.md`。

---

## 一、里程碑（M42 → M44）

### M42 · 版本一致性自动校验与命令面板对齐
- 新增 `scripts/verify-versions.mjs`，自动校验 `Cargo.toml`、`package.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`src/pages/Settings.tsx`、`website/src/lib/github.ts` 版本号严格一致。
- `package.json` 新增 `check:versions` 脚本。
- `src/components/CommandPalette.tsx` 补齐：复制 Maven `toolchains.xml`、复制 IDEA `misc.xml`、跳转构建工具页进行镜像测速。

### M43 · `maven/mod.rs` 拆分 `maven/backup.rs`
- 将 `list_maven_backups`、`restore_maven_backup`、`restore_maven_locked`、`create_backup`、`prune_backups` 与备份路径辅助函数拆至 `crates/jdeck-core/src/maven/backup.rs`，对外 `pub use backup::*;` 保持接口完全不变。

### M44 · 文档对齐与版本统一
- 更新 `plan/PROGRESS.md`（新增 `v0.5.0`–`v1.4.0` 版本索引表）。
- 全仓版本统一升至 `1.4.0`，同步 `CHANGELOG.md`、`README.md`、`README_EN.md`、`website/src/lib/github.ts`。
- 跑通 `node scripts/verify-versions.mjs` 及全部离线 Rust / 前端门禁。
