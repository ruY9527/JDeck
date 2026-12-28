# JDeck v1.0.0 GA 正式稳定版发布规划

> **版本目标**：`1.0.0`（首个正式稳定版：冻结 `1.x` 配置 / `.jdeck.json` / 快照 / CLI 契约，汇总 `v0.1.0`–`v0.9.0` 全部核心能力）  
> **前置基线**：`v0.9.0`（commit `73abdb4`）已完成 Doctor 100% 双语化、CLI 自动补全与 JDK 安全卸载、进程雷达 JDK 筛选及 [`plan/V1_0_CHECKLIST.md`](V1_0_CHECKLIST.md)。  
> **核心定位**：正式版不塞入实验性新特性，专注于契约冻结、文档完整、离线门禁全绿与跨平台发布就绪。

---

## 一、`1.x` 稳定性与兼容承诺

1. **配置文件契约**：`config.json` 保持 `schema_version = 1`；`v0.1.0`–`v0.9.0` 任意版本配置均可直接平滑升级至 `1.0.0`。
2. **项目工具链契约**：`.jdeck.json`（`jdk_id` / `java_version` / `maven_id` / `maven_version` / `gradle_id` / `gradle_version`）与 `.java-version` 在 `1.x` 生命周期内保持向后兼容。
3. **脱敏快照契约**：环境快照采用严格字段白名单，永不导出本机路径、用户名或代理凭据。
4. **CLI 命令契约**：冻结 `ls` / `current` / `use` / `local` / `projects` / `maven` / `gradle` / `init` / `ps` / `status [--disk]` / `env [--shell]` / `jdk import|rm` / `completions` / `snapshot` / `doctor [--json]` 的退出码与输出语义。
5. **更新策略定案**：`v1.0.0` 继续保持「应用内检查更新 + 仅打开 `https://github.com` 下载页」，签名静默热更新按 [`plan/RELEASE_SIGNING.md`](RELEASE_SIGNING.md) 留作 `v1.1.0+` 可选轨。

---

## 二、发布里程碑（M30 → M32）

### M30 · 发布前门禁与跨平台回归
- **离线门禁（已通过）**：`cargo fmt --check`、`cargo check -p jdeck-core --no-default-features --offline`、`cargo clippy -p jdeck-core -p jdeck-shim -p jdeck-cli --offline -- -D warnings`、`npm run typecheck`、`npm test`、`npm run build`、`npm run web:build`。
- **真机测试回归（需在 MSVC / macOS CI 执行）**：`cargo test --workspace --offline --locked`。

### M31 · 版本统一与发布产物
- 全仓版本统一为 `1.0.0`（`Cargo.toml`、`Cargo.lock`、`package.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`src/pages/Settings.tsx`、`website/src/lib/github.ts`）。
- 打包与校验（在对应平台 runner 执行）：Windows 便携 ZIP / NSIS / MSI 与 macOS DMG / TAR.GZ，通过 `scripts/verify-bundle.mjs` 并生成 SHA-256 清单。

### M32 · 文档与官网正式版升级
- 更新 `CHANGELOG.md`（正式版里程碑摘要）、`README.md`、`README_EN.md` 与官网兜底版本。

---

## 三、明确留到 `v1.1.0+` 的内容

- Tauri 签名静默热更新（需签名私钥与预缓存 `tauri-plugin-updater`）；
- 基于 `gradle-wrapper.properties` / `maven-wrapper.properties` 的一键安装缺失版本；
- IntelliJ IDEA `misc.xml` 与 `.sdkmanrc` 双向兼容读取；
- Linux AppImage / `.deb` 正式发行包。
