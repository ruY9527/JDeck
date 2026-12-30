# JDeck v2.0.0 里程碑规划与技术设计文档

> **版本目标**：`2.0.0`（自动化与生态成熟版：补齐 `v0.8`–`v1.9` CLI 真实二进制集成测试 + 全量 9 项门禁实机通过 + 全新 `v2.0.0` Windows 绿色便携包 + Scoop/Winget 清单真实 SHA-256 对齐）  
> **前置基线**：`v1.9.0`（commit `fb7bdfe`）已完成全工作区真机回归（152 Rust + 28 Node 全绿、`clippy --workspace --all-targets -D warnings` 零警告）。  
> **升级兼容性**：`config.json` 仍保持 `schema_version = 1`，`v0.1.0`–`v1.9.0` 配置零破坏平滑升级。

---

## 一、里程碑（M56 → M58）

### M56 · 补齐 `v0.8`–`v1.9` CLI 集成测试（`crates/jdeck-cli/tests/cli.rs`）
- 验证 `ls --json`、`projects --json`、`maven ls --json`、`gradle ls --json`、`doctor --json` 均退出码 0 且输出合法 JSON。
- 验证 `doctor` 默认退出 0、`doctor --strict` 在有警告/错误时退出 1。
- 验证 `env --shell sh|pwsh|cmd` 与 `completions bash|zsh|pwsh` 输出语法正确。
- 验证 `init` 默认拒绝覆盖已有 `.jdeck.json`，`--force` 正常覆写。

### M57 · 全量门禁跑通与 `v2.0.0` 绿色便携包交付
- 实机执行 `scripts/verify-all.ps1` 一次性跑通全部 9 项门禁。
- 构建全新 `JDeck_2.0.0_x86_64-pc-windows-msvc_portable_<hash>.zip` 并生成 `output/v2.0.0-windows-SHA256SUMS.txt`。
- 同步更新 `packaging/scoop/jdeck.json` 与 `packaging/winget/ruY9527.JDeck.yaml` 指向 `v2.0.0` 真实文件名与 SHA-256。

### M58 · 文档与版本统一
- 全仓 6 处版本统一升至 `2.0.0`。
- 汇总更新 `CHANGELOG.md`、`README.md`、`README_EN.md`、`plan/PROGRESS.md` 与最新真实测试基线。
