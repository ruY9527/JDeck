# JDeck v1.6.0 迭代规划与技术设计文档

> **版本目标**：`1.6.0`（只读 CLI 全量 `--json` 齐平：`ls --json` / `ps --json` + Scoop 便携版分发清单模板）  
> **前置基线**：`v1.5.0`（commit `a954bac`）已完成 CI `check:versions` 门禁、`jdeck-cli projects --json` 与 `plan/PROGRESS.md` 索引。

---

## 一、里程碑（M47 → M48）

### M47 · 只读 CLI 命令 `--json` 齐平
- `crates/jdeck-core/src/jvm.rs`：新增 `processes_to_pretty_json`。
- `crates/jdeck-core/src/model.rs`：新增 `jdks_to_pretty_json`（复用 `serde_json`，零新依赖）。
- `crates/jdeck-cli/src/jdk.rs`：支持 `jdeck-cli ls [--json]` / `list [--json]`。
- `crates/jdeck-cli/src/snapshot_cmd.rs`：支持 `jdeck-cli ps [--json]`。
- `crates/jdeck-cli/src/main.rs`：更新 `--help` 文本。

### M48 · Scoop 分发清单模板与文档收尾
- 新增 `packaging/scoop/jdeck.json` 模板（基于 Windows x64 便携 ZIP）。
- 同步更新 `plan/PROGRESS.md`、`CHANGELOG.md`、`README.md`、`README_EN.md`、`website/src/lib/github.ts` 与全仓版本号至 `1.6.0`。
- 跑通 `npm run check:versions` 及全部离线 Rust / 前端门禁。
