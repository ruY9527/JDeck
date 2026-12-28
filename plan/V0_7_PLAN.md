# JDeck v0.7.0 迭代规划与技术设计文档

> **版本目标**：`0.7.0`（桌面端闭环收口 + Doctor 诊断扩展 + CLI 总览与导入 + 全仓文档对齐与版本号统一）  
> **前置基线**：`v0.6.0`（commit `11341ee`）已完成全工具链 `.jdeck.json`、Gradle 快照脱敏与激活、Unix Shell Profile 核心模块、CLI 镜像/缓存/初始化命令及 4 个最大 `.rs` 文件的模块化拆解。  
> **核心升级定位**：补齐 `v0.6.0` 尚未接通桌面的 Unix Profile 与 `.jdeck.json` 导出闭环，增加实用的一行 `jdeck-cli status` 与 `jdk import`，清偿 `README.md` / `README_EN.md` 停留在 `v0.4.0` 的文档债务。

---

## 一、全局工程约束

1. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 通过，不引入未缓存的外部 crate 或 npm 包。
2. **向后兼容 `v0.1.0`–`v0.6.0` 配置**：`config.json` 保持 `schema_version = 1`；所有新增字段带 `#[serde(default)]`。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - 所有新增 UI / Doctor 文案同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，保证 `tests/i18n.test.mjs` 100% Key 对齐。
4. **安全底线与测试隔离**：所有写盘测试仅使用临时目录，绝不触碰真实 `~/.zshrc`、`~/.bashrc`、`~/.m2`、`~/.gradle`、`HKLM` 或用户终端 Profile。

---

## 二、里程碑详细设计（M21 → M23）

### M21 · 桌面端功能闭环（Unix Profile + `.jdeck.json` + 命令面板）

1. **Unix Shell 终端接入上桌面**
   - `src-tauri/src/commands/terminal.rs` 与 `src-tauri/src/lib.rs` 注册 `install_unix_profile` 与 `remove_unix_profile`（Unix 平台调用 `unix_profile::install_at` / `uninstall_at`，非 Unix 平台返回可读错误）。
   - `src/lib/ipc.ts` 封装对应调用；`src/components/TerminalConnection.tsx` 在非 Windows 平台展示 `zsh` / `bash` 状态与一键接入/卸载按钮。
2. **Projects 页 `.jdeck.json` 导出闭环**
   - `src-tauri/src/commands/projects.rs` 与 `src-tauri/src/lib.rs` 注册 `write_project_jdeck_json`（复用 `jdeck_core::projects::write_jdeck_json`，默认不覆写已有文件，传 `force: true` 才覆盖）。
   - `src/lib/ipc.ts` 封装调用；`src/pages/Projects.tsx` 项目卡片提供「导出 `.jdeck.json`」按钮与冲突确认状态提示。
3. **命令面板快捷动作**
   - `src/components/CommandPalette.tsx` 补充：复制 `org.gradle.java.home`、复制 `export JAVA_HOME`、跳转环境快照设置。

---

### M22 · 诊断升级与 CLI 总览/导入

1. **Doctor 只读诊断扩展（`crates/jdeck-core/src/doctor.rs`）**
   - 新增检查项：校验已绑定项目目录下的 `.jdeck.json` 是否存在语法错误或冲突字段；输出结构化 `title_key` / `detail_key` + `params`。
2. **CLI 总览与导入（`crates/jdeck-cli/src/`）**
   - 新增 `jdeck-cli status`：紧凑输出当前目录生效的 JDK / Maven / Gradle、镜像源预设及终端接入状态。
   - 新增 `jdeck-cli jdk import <dir>`：复用 `scan::import_jdk`，支持无 GUI 注册本地 JDK。

---

### M23 · 全仓文档对齐、模块收尾与版本发布

1. **版本与文档对齐**
   - 全项目版本统一升级至 `0.7.0`（根 `Cargo.toml`、`Cargo.lock`、`package.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`src/pages/Settings.tsx`）。
   - 更新 `README.md`、`README_EN.md`（从 `0.4.0` 升级至 `0.7.0`）与 `CHANGELOG.md`。
2. **验证门禁**
   - 前端：`npm run typecheck`、`npm test`、`npm run build`、`npm run web:build`。
   - Rust：`cargo fmt --check`、`cargo check -p jdeck-core --no-default-features --offline`、`cargo clippy -p jdeck-core -p jdeck-shim -p jdeck-cli --offline -- -D warnings`。
   - 完整链接回归：在已加载 MSVC `link.exe` 的本地终端运行 `cargo test --workspace --offline`。

---

## 三、明确不纳入 `v0.7.0` 的内容

- 不做静默无签名自动更新；
- 不做项目 `pom.xml` / `build.gradle` 的侵入式自动改写；
- 不做常驻后台守护进程；
- 不改变 `config.json` 的 `schema_version = 1`；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
