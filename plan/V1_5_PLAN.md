# JDeck v1.5.0 迭代规划与技术设计文档

> **版本目标**：`1.5.0`（CI 版本一致性门禁 + `jdeck-cli projects --json` + `plan/PROGRESS.md` 文档闭环）  
> **前置基线**：`v1.4.0`（commit `b71d56a`）已完成 `scripts/verify-versions.mjs`、命令面板对齐与 `maven/backup.rs` 拆解。

---

## 一、里程碑（M45 → M46）

### M45 · CI 门禁接入与 `jdeck-cli projects --json`
- `.github/workflows/desktop.yml`：`checks` job 接入 `npm run check:versions`，每次 PR / Push / Tag 自动防版本号漂移。
- `crates/jdeck-core/src/projects.rs`：新增 `list_projects_to_pretty_json`。
- `crates/jdeck-cli/src/jdk.rs` 与 `main.rs`：支持 `jdeck-cli projects [--json]`。

### M46 · 文档闭环与版本收尾
- 更新 `plan/PROGRESS.md` 补齐 `v0.5.0`–`v1.5.0` 版本演进索引。
- 全仓版本统一升至 `1.5.0`，同步 `CHANGELOG.md`、`README.md`、`README_EN.md`、`website/src/lib/github.ts`。
- 跑通 `npm run check:versions` 及全部离线 Rust / 前端门禁。
