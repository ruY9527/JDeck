# JDeck v1.7.0 迭代规划与技术设计文档

> **版本目标**：`1.7.0`（只读 CLI 列表命令 100% `--json` 齐平：`maven ls --json` / `gradle ls --json` + macOS Homebrew Cask 分发模板）  
> **前置基线**：`v1.6.0`（commit `619ab32`）已完成 `jdeck-cli ls --json` / `ps --json` 与 `packaging/scoop/jdeck.json`。

---

## 一、里程碑（M49 → M50）

### M49 · `jdeck-cli maven ls --json` & `gradle ls --json`
- `crates/jdeck-core/src/maven/install.rs`：新增 `mavens_to_pretty_json`。
- `crates/jdeck-core/src/gradle/install.rs`：新增 `gradles_to_pretty_json`。
- `crates/jdeck-cli/src/tools.rs` 与 `main.rs`：支持 `maven ls [--json]` 与 `gradle ls [--json]`，补齐全部只读列表命令的机器可读输出。

### M50 · macOS Homebrew Cask 模板与文档对齐
- 新增 `packaging/homebrew/jdeck.rb` 与 `packaging/README.md`。
- 更新 `plan/PROGRESS.md`、`CHANGELOG.md`、`README.md`、`README_EN.md`、`website/src/lib/github.ts` 与全仓版本号至 `1.7.0`。
- 跑通 `npm run check:versions` 及全部离线 Rust / 前端门禁。
