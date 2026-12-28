# JDeck v0.6.0 迭代规划与技术设计文档

> **版本目标**：`0.6.0`（全工具链 `.jdeck.json` + 快照补齐 Gradle + Unix Shell 接入 + CLI 镜像/缓存/初始化闭环 + 文档债务清偿）  
> **前置基线**：`v0.5.0`（commit `6d52251`）已完成 M15–M17（Gradle 多版本热切换、安全缓存治理、诊断双语化、CLI 对齐、VS Code 配置助手）。  
> **核心升级定位**：让项目级 `.jdeck.json` 与环境快照覆盖完整的 JDK / Maven / Gradle 三件套，补齐 Unix Shell 终端接入与 CLI 镜像/缓存闭环，并清偿 `v0.5.0` 未同步的文档与版本日志债务。

---

## 一、全局工程约束（所有里程碑必须严格遵守）

1. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 编译与测试通过，不引入新的外部 crate 或 npm 包。
2. **向后兼容 `v0.1.0`–`v0.5.0` 配置与快照**：`config.json` 保持 `schema_version = 1`；`.jdeck.json` 新增字段均为 `Option<String>` 且兼容旧版仅含 `jdk_id` / `java_version` 的文件；`Snapshot` 新增 `#[serde(default)] pub gradles: Vec<SnapshotGradle>`，兼容旧版无 Gradle 快照。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline --locked` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - 所有新增 UI 与提示文案同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，保证 `tests/i18n.test.mjs` 100% Key 对齐。
4. **安全底线与测试隔离**：
   - Unix Profile 写入前必须生成备份与 receipt，采用同目录临时文件原子替换；卸载执行 compare-before-restore，不破坏块外内容；
   - CLI 缓存清理默认仅预览，删除必须显式传递 `--yes`；
   - 所有写盘测试只使用临时目录，绝不读写真实 `~/.m2`、`~/.gradle`、`~/.zshrc`、`~/.bashrc`、`HKLM` 或用户终端 Profile。

---

## 二、里程碑详细设计（M18 → M20）

### M18 · 全工具链团队一致性（`.jdeck.json` + 快照补齐 Gradle）

1. **扩展 `.jdeck.json`（`crates/jdeck-core/src/selection.rs`）**
   - `LocalConfig` 新增可选字段：`maven_id`、`maven_version`、`gradle_id`、`gradle_version`（保持 `#[serde(deny_unknown_fields)]` 防止拼写错误静默忽略）。
   - `resolve_maven` / `resolve_gradle` 优先级更新为：`JDECK_MAVEN_VERSION` / `JDECK_GRADLE_VERSION` > 就近 `.jdeck.json` > 项目绑定 > 全局激活；显式声明但未安装时返回明确错误，不静默回退。
   - `projects.rs` 新增 `write_project_jdeck_json`（显式触发，不自动改写用户仓库文件）与 `inspect` 中 `.jdeck.json` 的 Maven/Gradle 读取支持。
2. **环境快照补齐 Gradle（`crates/jdeck-core/src/snapshot.rs`）**
   - 新增 `SnapshotGradle { version: String, is_active: bool }`（严禁导出本机路径）。
   - `Snapshot` 新增 `#[serde(default)] pub gradles: Vec<SnapshotGradle>`。
   - `SnapshotPreview` 新增 `#[serde(default)] pub missing_gradles: Vec<SnapshotGradle>`。
   - `export`、`preview`、`apply` 均纳入 Gradle 版本比对与已就绪激活；Settings 快照卡片同步展示 Gradle 差异与缺失提示。

---

### M19 · 跨平台终端接入、CLI 闭环与 IDE 助手增强

1. **Unix Shell Profile 接入（`crates/jdeck-core/src/terminal/unix_profile.rs`）**
   - 面向 macOS / Linux（同时在全平台可编译与通过临时目录单元测试），托管 `~/.zshrc` 与 `~/.bashrc` 的 `# >>> JDeck managed >>>` / `# <<< JDeck managed <<<` 标记块。
   - 幂等前置 `<JDECK_HOME>/shims` 到 `PATH`；写入前写备份与 receipt；卸载执行 compare-before-restore（未改精确恢复，有块外编辑仅剥除托管块，块损坏拒绝覆盖）。
   - `TerminalStatus` 新增 `unix` 字段，`TerminalConnection` 按平台展示对应接入说明与操作状态。
2. **CLI 能力对齐（`crates/jdeck-cli/src/main.rs`）**
   - 新增 `jdeck-cli maven mirror [official|aliyun|tencent|huawei]` 与 `jdeck-cli gradle mirror [official|aliyun|tencent|huawei]`。
   - 新增 `jdeck-cli maven cache scan | clean [--yes]` 与 `jdeck-cli gradle cache ls | clean <dir> [--yes]`。
   - 新增 `jdeck-cli init [--jdk <id|major>] [--maven <id|ver>] [--gradle <id|ver>] [--force]`，在当前目录生成受控 `.jdeck.json`（默认不覆写已有文件）。
3. **IDE 配置助手增强（`src/pages/Installed.tsx`）**
   - 在现有 `JAVA_HOME` 与 VS Code `java.configuration.runtimes` 一键复制之外，补充 `org.gradle.java.home` 与 Shell `export JAVA_HOME` 片段复制。

---

### M20 · 发布债务清偿与 `v0.6.0` 收尾交付

1. **文档与版本统一**
   - 全项目版本统一为 `0.6.0`（根 `Cargo.toml`、`Cargo.lock`、`package.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`src/pages/Settings.tsx`）。
   - 一次性补齐 `v0.5.0` 与 `v0.6.0` 的 `CHANGELOG.md`、`README.md`、`README_EN.md`。
2. **自动化测试与离线门禁**
   - 新增单元测试：`.jdeck.json` 全工具链解析与优先级、Snapshot 旧版兼容 + Gradle 脱敏断言、Unix Profile 幂等安装/块外编辑保留/篡改保护/回滚、CLI 新增子命令。
   - 离线门禁全绿：`cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo check -p jdeck-core --no-default-features --offline --locked`、`cargo test --workspace --offline --locked`、`npm run typecheck`、`npm test`、`npm run build`。

---

## 三、明确不纳入 `v0.6.0` 的内容

- 不做静默无签名自动更新（`plan/RELEASE_SIGNING.md` 仍保留为签名密钥就绪后的独立轨）；
- 不做项目 `pom.xml` / `build.gradle` 的侵入式自动改写；
- 不做常驻后台守护进程（文件监听 / 持续进程轮询）；
- 不改变 `config.json` 的 `schema_version = 1`；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
