# JDeck v1.9.0 迭代规划与技术设计文档

> **版本目标**：`1.9.0`（全工作区真机回归加固：跑通 `cargo clippy --workspace --all-targets` 与 `cargo test --workspace` + 一键门禁脚本 `scripts/verify-all.ps1` + 刷新真实测试基线）  
> **前置基线**：`v1.8.0`（commit `fd8a481`）已修复 `shim_source` 漏导入并完成零警告 Windows x64 便携包构建。

---

## 一、里程碑（M53 → M55）

### M53 · 全工作区真机回归（含 `src-tauri`）
- 在本机 MSVC 工具链下完整执行：
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`
  - `cargo test --workspace --offline --locked`
- 修复发现的任何失败测试、过期断言或编译/clippy 告警。

### M54 · 一键门禁脚本与真实测试基线
- 新增 `scripts/verify-all.ps1` 串联全量离线门禁。
- 用实际跑通的 Rust + Node 测试数量刷新 `README.md`、`README_EN.md`、`plan/PROGRESS.md`。

### M55 · 版本与文档对齐
- 全仓版本统一升至 `1.9.0`（含 `CHANGELOG.md`、`website/src/lib/github.ts`）。
