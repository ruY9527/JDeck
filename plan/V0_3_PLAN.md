# JDeck v0.3.0（V2.0 生态收官版）迭代规划与技术设计文档

> **版本目标**：`0.3.0`（对应总规划 V2.0 收官：国际化 + Gradle 镜像 + 应用内更新检查 + 开源发版规范化）  
> **前置基线**：`v0.2.0` 已完成 M1–M8 全部核心与进阶功能（96/96 Rust 测试 + 6/6 Node 测试通过，含 Projects 项目绑定、CMD/PowerShell 双终端接入、Maven 镜像管家、伴生 CLI `jdeck-cli`、单实例窗口唤起及 Windows 全套交付包）。  
> **核心目标**：打磨成为一款**面向全球开发者、开箱即用、可直接作为代表作发布到 GitHub Release 的跨平台开源桌面应用**。

---

## 一、全局工程约束（所有里程碑必须严格遵守）

1. **零未缓存外部依赖（离线锁死）**：
   - 全程保持 `cargo ... --offline --locked` 可编译与测试，**禁止引入本地 Cargo / npm 缓存中不存在的新外部 crate 或 npm 包**。
   - i18n 使用零依赖的强类型 TypeScript 字典；更新检查复用已有的系统 `curl` 传输层（`transport.rs`）与已缓存的 `semver` crate。
2. **向后兼容老版本配置**：
   - `config.json` 保持 `schema_version = 1`，新增字段（如 `language`）必须带 `#[serde(default)]`，确保从 `v0.1.0` / `v0.2.0` 无痛平滑升级。
3. **不破坏 `jdeck-shim` 极简特性与现有测试**：
   - `cargo check -p jdeck-core --no-default-features --offline --locked` 必须持续通过；
   - 严禁修改、放宽或 `#[ignore]` 任何现有 96 项 Rust 测试与 6 项 Node 测试。
4. **安全与可回滚底线**：
   - 所有对用户外部文件（如 `~/.gradle/init.d/jdeck-mirrors.gradle`）的修改必须先备份到 `<JDECK_HOME>/backups/`、原子替换，并遵循 `compare-before-restore` 防误覆盖保护；
   - 所有测试均在隔离临时目录运行，严禁触碰用户真实的 `~/.gradle`、`~/.m2`、`HKLM` 或真实 PowerShell Profile。

---

## 二、里程碑详细设计（M9 → M11）

### M9：中英双语国际化（i18n，前端 + 原生托盘）

> **目标**：让 JDeck 既服务国内开发者，也能无障碍面向 GitHub 国际开源社区用户。

#### 1. 配置模型扩展（`crates/jdeck-core`）
- 在 `model.rs` 中新增 `Language` 枚举：`System`（默认）、`ZhCn`（`"zh-CN"`）、`EnUs`（`"en-US"`），并在 `Config` 与 `management::Settings` 中增加 `#[serde(default)] pub language: Language`。
- 保持 `config.json` `schema_version = 1`，老配置文件缺少 `language` 字段时自动反序列化为 `Language::System`。

#### 2. 前端强类型零依赖 i18n（`src/i18n/`）
- 目录结构：
  - `src/i18n/zh-CN.ts`：完整简体中文词典（按页面/模块分组，扁平或强类型嵌套 Key）；
  - `src/i18n/en-US.ts`：完整英文词典（使用 TypeScript `satisfies typeof zhCN` 或同等约束，确保编译期强制 100% Key 对齐）；
  - `src/i18n/index.ts`：提供 `resolveLocale(language, navigatorLanguage)`、`t(key, params?)` 与 `useI18n()` Hook。
- 全量替换前端硬编码中文：
  - `src/App.tsx`（左侧导航、版本标签、主题切换 aria-label、错误提示关闭按钮）
  - 全部 6 个页面（`Installed`、`Download`、`Projects`、`Maven/BuildTools`、`Doctor`、`Settings`）与 `TerminalConnection` 组件；
  - `Settings` 页面「外观与语言」区新增 **语言选择器**（跟随系统 / 简体中文 / English），切换并保存后全局界面与托盘实时生效。

#### 3. Tauri 原生系统托盘双语同步（`src-tauri/src/tray.rs`）
- 根据 `config.language`（当为 `System` 时根据系统区域或默认回落）实时渲染托盘菜单项：
  - 状态行（`尚未选择 Java 环境` / `No JDK selected`）
  - `打开 JDeck` / `Open JDeck`
  - `设置` / `Settings`
  - `退出` / `Quit`
  - Tooltip（`JDeck · Java 环境控制台` / `JDeck · Java Environment Control Deck`）
- `apply_config` 刷新托盘菜单时自动同步最新语言。

#### 4. M9 验收标准
- Rust 单元测试覆盖：`Language` 序列化/反序列化与老配置无 `language` 字段的默认兼容。
- Node 测试（`tests/i18n.test.mjs`）覆盖：`zh-CN` 与 `en-US` 的 Key 集合 100% 一致、无空字符串、占位符变量（如 `{version}`、`{count}`）成对一致、`resolveLocale` 边界测试。

---

### M10：Gradle 镜像源管家 + 应用内版本更新检查

#### 1. Gradle 镜像源与缓存可视化管家（`crates/jdeck-core/src/gradle.rs`）
- **探测能力（`inspect_gradle(profile_home, store)`）**：
  - 定位 `~/.gradle`（优先尊重 `GRADLE_USER_HOME` 环境变量）与初始化脚本 `~/.gradle/init.d/jdeck-mirrors.gradle`；
  - 只读探测本机 `gradle` 可执行路径与版本（可选，无 Gradle 时友好提示而非报错）；
  - 识别当前托管脚本对应的镜像预设（`official` / `aliyun` / `tencent` / `huawei` / `custom`）；
  - 计算 `~/.gradle/caches` 目录磁盘占用（异步非阻塞）；
  - 列出 `<JDECK_HOME>/backups/gradle-init-*.gradle` 备份清单。
- **零侵入 `init.d` 镜像管理（`apply_gradle_mirror` / `restore_gradle_backup`）**：
  - 采用 Gradle 官方 `init.d` 脚本机制，不修改任何用户的项目 `build.gradle`；
  - 预设镜像源：
    - **官方源（直连）**：若托管脚本存在，备份后安全移除；
    - **阿里云**：映射 `mavenCentral()` / `google()` / `gradlePluginPortal()` 至 `https://maven.aliyun.com/repository/public`、`google`、`gradle-plugin`；
    - **腾讯云**：`https://mirrors.cloud.tencent.com/nexus/repository/maven-public/`；
    - **华为云**：`https://repo.huaweicloud.com/repository/maven/`；
  - 脚本头部写入明确标记注释（`// Managed by JDeck - Gradle mirrors`），若检测到用户手动改写了该脚本且与托管指纹不一致，拒绝粗暴覆盖；
  - 每次写入/移除前先备份原内容到 `<JDECK_HOME>/backups/`，原子替换，恢复时执行 `compare-before-restore`。
- **前端整合（保持左侧导航精简为 6 项）**：
  - 将原 `Maven` 页面升级为 **构建工具（Maven & Gradle）** 双 Tab 页面（`src/pages/BuildTools.tsx`，或在 `Maven.tsx` 内提供 `Maven` / `Gradle` 切换 Tab），完整覆盖中英双语。

#### 2. 应用内版本更新检查（`crates/jdeck-core/src/updater.rs`）
- **机制设计（零新增外部 crate，天然支持代理与离线容错）**：
  - 复用 `transport.rs`（系统 `curl`，强制 HTTPS、走 `config.proxy` 配置、支持取消与超时）请求 GitHub Releases API：`https://api.github.com/repos/<owner>/<repo>/releases/latest`（仓库地址抽为可配置常量，支持测试注入 mock JSON 解析）；
  - 使用已缓存的 `semver` crate 严格解析 `tag_name`（去除可选 `v` 前缀）与 `env!("CARGO_PKG_VERSION")` 进行语义化版本比较；
  - 匹配当前 OS + 架构的推荐安装包资产名（如 Windows x64 匹配 `.exe` / `.msi` / `portable*.zip`，macOS 匹配 `.dmg`），返回 `UpdateCheckResult { current_version, latest_version, has_update, release_url, published_at, notes_summary, recommended_asset }`；
  - 注册 Tauri Command `check_for_updates` 与 `open_external_url`（仅允许 `https://` 白名单协议，防止任意命令注入）；
  - 在 `Settings` 页面新增「关于与更新」卡片：展示当前版本号、点击「检查更新」、有新版本时展示更新摘要与「前往下载页」按钮；离线或网络失败时给出清晰友好提示。
- **预留签名热更新文档**：新增 `plan/RELEASE_SIGNING.md`，记录未来启用 Tauri Updater 自动静默更新所需的签名密钥生成与 GitHub Secrets 配置步骤。

#### 3. M10 验收标准
- Rust 单元测试覆盖：
  - Gradle 4 套预设脚本生成、幂等写入、外部手工修改拒绝覆盖、备份与 `compare-before-restore` 恢复、`official` 清理；
  - Updater 的 `semver` 版本比较（`0.3.0 < 0.3.1`、`0.3.0 == 0.3.0`、`0.3.0 > 0.2.9`、预发布版、非法 tag 容错）、GitHub Release JSON 解析与按 OS/Arch 匹配资产、非 `https://` URL 拒绝校验。

---

### M11：`v0.3.0` 版本升级、开源文档打磨与全量打包交付

1. **统一升级版本号至 `0.3.0`**：
   - `Cargo.toml`（workspace version）、`Cargo.lock`、`package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`（及 CLI `--version` 自动读取 `CARGO_PKG_VERSION`）。
2. **开源展示文档升级**：
   - 更新 `README.md`（中文）并新增 `README_EN.md`（英文），相互顶部链接，涵盖功能亮点、架构图、快速安装、CLI 命令表、安全边界；
   - 新增 `CHANGELOG.md`，清晰记录 `v0.1.0`、`v0.2.0`、`v0.3.0` 完整演进日志；
   - 核对 `.github/workflows/desktop.yml` 确保 `v0.3.0`（含 `jdeck-cli`、Node i18n 测试、全平台打包）与最新脚本 100% 同步。
3. **全量门禁与 Windows Release 打包**：
   - 全量执行：`cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings`、`cargo test --workspace --offline --locked --no-fail-fast`、`cargo check -p jdeck-core --no-default-features --offline --locked`、`npm run typecheck`、`npm run test`、`npm run build`；
   - 重新构建并校验 `v0.3.0` 交付产物：
     - `node scripts/prepare-shim.mjs`
     - `.\scripts\package-portable.ps1 -Build`
     - `npm run tauri -- build --bundles nsis,msi -- --offline --locked`
     - `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host`
   - 输出 `output/v0.3.0-windows-SHA256SUMS.txt` 并完整更新 `plan/PROGRESS.md`。

---

## 三、总验收门禁清单（v0.3.0 完成标准）

| 检查项 | 目标 |
| :--- | :--- |
| Rust 质量门禁 | `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings` 零警告 |
| Rust 全量测试 | 原有 96 项 + M9/M10 新增测试 100% 通过，0 failed，0 ignored |
| 精简 Shim 约束 | `cargo check -p jdeck-core --no-default-features --offline --locked` 通过 |
| 前端与 i18n 测试 | `npm run typecheck`、`npm run test`（含 i18n 字典一致性测试）、`npm run build` 全部退出码 0 |
| 文档与 CI 对齐 | `README.md`、`README_EN.md`、`CHANGELOG.md`、`plan/RELEASE_SIGNING.md`、`desktop.yml` 完整一致 |
| 发布产物 | `v0.3.0` Windows x64 便携 ZIP + NSIS `.exe` + MSI `.msi` 全部生成且 SHA-256 校验通过 |
