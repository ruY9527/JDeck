# JDeck v1.0.0 正式版发布验收清单

> 目标：在从 `v0.9.0` 迈向 `v1.0.0` 之前，逐项确认稳定性、安全性、跨平台兼容性与发布产物完整性。

## 1. 功能与兼容性
- [ ] `config.json` 保持 `schema_version = 1`，`v0.1.0`–`v0.9.0` 配置可直接平滑升级。
- [ ] JDK / Maven / Gradle 三套多版本管理与 Shim 热切换在 Windows 与 macOS 上验证通过。
- [ ] 项目级 `.jdeck.json` 与 `.java-version` 优先级严格符合文档约定。
- [ ] 环境快照导出严格脱敏（不含本机路径、用户名、代理凭据），导入兼容旧版快照。
- [ ] 前端英文界面（`en-US`）无硬编码中文残留（含 Doctor 全部体检项）。

## 2. 安全与可逆性
- [ ] 所有写盘操作（CMD AutoRun、PowerShell Profile、Unix Shell Profile、Maven `settings.xml`、Gradle `init.d`）均支持前置备份与 compare-before-restore。
- [ ] 进程雷达终止前二次校验目标 PID 仍为 Java 进程。
- [ ] 缓存清理与 `jdeck-cli jdk rm` 默认仅预览，显式确认后才删除。
- [ ] 确定签名热更新策略：按 `plan/RELEASE_SIGNING.md` 启用签名 Updater，或正式保留「检查更新 + 手动打开下载页」。

## 3. 工程门禁与发布产物
- [ ] `cargo fmt --check` 通过。
- [ ] `cargo check -p jdeck-core --no-default-features --offline --locked` 通过。
- [ ] `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` 通过。
- [ ] `cargo test --workspace --offline --locked` 在已加载 MSVC `link.exe` 的 Windows 终端与 macOS runner 全绿。
- [ ] `npm run typecheck && npm test && npm run build && npm run web:build` 全绿。
- [ ] 产物校验：`scripts/verify-bundle.mjs` 与 `SHA256SUMS` 生成并归档。
- [ ] GitHub Release 说明、`CHANGELOG.md`、`README.md`、`README_EN.md` 与 `website/` 版本号全部对齐 `1.0.0`。
