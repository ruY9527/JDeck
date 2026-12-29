# JDeck v1.8.0 迭代规划与技术设计文档

> **版本目标**：`1.8.0`（方向 A：Winget 分发清单模板 + 全新 `v1.8.0` Windows 绿色便携包交付 + 校验清单归档）  
> **前置基线**：`v1.7.0`（commit `008436d`）已完成全部只读 CLI `--json` 齐平与 Homebrew Cask 模板。  
> **核心定位**：补齐 Windows Winget 模板实现 Scoop + Homebrew + Winget 三件套，并为 `v1.1`–`v1.8` 的全部新能力构建全新的 Windows x64 Release 绿色便携包。

---

## 一、里程碑（M51 → M52）

### M51 · Winget 清单模板与包生态文档完善
- 新增 `packaging/winget/ruY9527.JDeck.yaml`。
- 更新 `packaging/README.md` 纳入 Winget 清单说明。
- 全仓版本统一升至 `1.8.0`，更新 `plan/PROGRESS.md`、`CHANGELOG.md`、`README.md`、`README_EN.md`、`website/src/lib/github.ts`。

### M52 · 离线门禁与 `v1.8.0` Windows 便携包交付
- 跑通 `npm run check:versions` 及全部离线 Rust / 前端门禁。
- 使用 `scripts/package-portable.ps1 -Build` 构建全新的 `JDeck_1.8.0_x86_64-pc-windows-msvc_portable_<hash>.zip` 并写入 `output/v1.8.0-windows-SHA256SUMS.txt`。
