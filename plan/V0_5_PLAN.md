# JDeck v0.5.0 迭代规划与技术设计文档

> **版本目标**：`0.5.0`（Gradle 多版本热切换 + 安全缓存治理 + 诊断双语化 + CLI 对齐与 IDE 配置助手）  
> **前置基线**：`v0.4.0` 已完成 M1–M14 全部功能与审计修复 `52bcb82`（Rust 141/141 + Node 28/28 测试通过，含 JVM 进程雷达、Maven 多版本热切换、全局命令面板、脱敏环境快照、双语界面与托盘、Projects、CMD/PowerShell、Maven/Gradle 镜像、伴生 CLI 与更新检查）。  
> **核心升级定位**：让 Gradle 与 Maven 能力完全对称，清偿诊断文案双语化债务，提供安全的本地构建缓存清理与开箱即用的 IDE/CLI 协作体验。

---

## 一、全局工程约束（所有里程碑必须严格遵守）

1. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 编译与测试通过，不引入新的外部 crate 或 npm 包。
2. **向后兼容 `v0.1.0`–`v0.4.0` 配置**：`config.json` 保持 `schema_version = 1`，所有新增字段（`gradles`、`active_gradle_id`、`gradles_dir`、`Project.gradle_id`）必须带 `#[serde(default)]`。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline --locked` 持续通过；
   - `JAVA_TOOLS` 保持 13 项精简不变，仅 `SHIM_TOOLS` 新增 `gradle`；
   - 所有新增 UI 与 Doctor i18n 文案同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，保证 `tests/i18n.test.mjs` 100% Key 对齐。
4. **安全底线与测试隔离**：
   - 缓存清理仅允许删除预览清单中明确识别的残留文件或用户确认的 Gradle 缓存子目录，绝不触碰正常 `.jar` / `.pom`；
   - Gradle 在线安装强制 HTTPS、校验 SHA-256、仅提交阶段持锁、隔离目录原子 commit 与回滚；
   - 所有写盘测试只使用临时目录与受控子进程，绝不读写真实 `~/.gradle`、`~/.m2`、`HKLM` 或用户终端 Profile。

---

## 二、里程碑详细设计（M15 → M17）

### M15 · Gradle 多版本管理与 Shim 热切换

1. **配置模型（`crates/jdeck-core/src/model.rs`）**
   - 新增 `GradleSource`（`managed` / `imported`）与 `GradleInstall`（`id`、`name`、`version`、`path`、`source`、`size_bytes`）。
   - `Config` 新增 `gradles: Vec<GradleInstall>`、`active_gradle_id: Option<String>`、`gradles_dir: Option<PathBuf>`，全部 `#[serde(default)]` 并纳入 `validate()`。
   - `Project` 新增 `#[serde(default)] pub gradle_id: Option<String>`，并在 `bind_project` 重绑 JDK 时保留已有 `maven_id` 与 `gradle_id`。
2. **后端管理（`crates/jdeck-core/src/gradle.rs`）**
   - `parse_gradle_core_version(dir)`：从 `lib/gradle-core-*.jar` 解析精确版本号；
   - `import_gradle(store, dir)`：校验 `bin/gradle`（Windows 含 `bin/gradle.bat`），归一化路径幂等登记；
   - `gradle_catalog()`：精选稳定版（`8.10.2`、`8.8`、`7.6.4`），提供官方与国内镜像地址及 `.sha256` 校验边车地址；
   - `install_gradle` / `commit_gradle_install` / `remove_gradle` / `activate_gradle`：复用 `transport.rs` + SHA-256 校验 + 隔离提交与回滚，保护激活中及项目绑定的版本。
3. **Shim / 选择 / CLI 联动**
   - `crates/jdeck-core/src/selection.rs`：`SHIM_TOOLS` 新增 `"gradle"`，新增 `resolve_gradle` / `select_gradle`（优先级：`JDECK_GRADLE_VERSION` > 项目绑定 `gradle_id` > 全局 `active_gradle_id`）。
   - `crates/jdeck-shim/src/main.rs`：支持 `gradle` 转发，注入 `GRADLE_HOME` 与当前 `JAVA_HOME`（Windows 直接通过 `Command::new(&script)` 保留标准库安全转义）。
   - `crates/jdeck-core/src/shims.rs`：支持包含 `gradle` 的 manifest，并兼容旧 13 / 14 项 manifest 平滑升级。
   - `crates/jdeck-cli/src/main.rs`：新增 `gradle ls|current|use <id|version>|local <id|version|--clear>`。
4. **项目 Wrapper 识别与前端整合**
   - `crates/jdeck-core/src/projects.rs`：`ProjectInspection` 增加 `wrapper_hint: Option<String>`（探测 `gradle/wrapper/gradle-wrapper.properties` 与 `.mvn/wrapper/maven-wrapper.properties`），新增 `bind_project_gradle`。
   - 前端：`GradlePanel` 顶部增加 Gradle 版本管理区；`Projects` 卡片增加 Gradle 版本绑定下拉框与 Wrapper 提示；`CommandPalette` 增加 Gradle 切换命令。

---

### M16 · 安全缓存治理与诊断全面双语化

1. **Doctor 结构化双语输出（`crates/jdeck-core/src/doctor.rs`）**
   - `Check` 新增 `title_key: Option<String>`、`detail_key: Option<String>`、`params: BTreeMap<String, String>`（保留原有 `title` / `detail` 兼容 CLI 与既有消费者）。
   - 新增检查项：本机 `current` 目标有效性、以及 `mvn` / `gradle` 命中状态提示。
   - `Doctor.tsx` 优先使用 `title_key` / `detail_key` + `params` 通过 `t()` 渲染，无 key 时回退至 `title` / `detail`。
2. **Maven / Gradle 安全缓存清理**
   - `maven.rs`：`scan_maven_stale_files(profile_home)` 只扫描 `*.lastUpdated` 与 `_remote.repositories` 残留文件并统计数量与体积；`clean_maven_stale_files(profile_home)` 按规则安全删除残留文件，绝不触碰 `.jar` / `.pom`。
   - `gradle.rs`：`list_gradle_cache_dirs(home)` 列出 `caches/` 下的直接子目录及体积；`clean_gradle_cache_dir(home, name)` 校验目录名不含路径分隔符且为 `caches/` 的真实直接子目录后删除。
   - 前端：在 Maven / Gradle 面板中各自增加简洁的缓存扫描与确认清理操作。

---

### M17 · CLI 对齐、IDE 配置助手与 `v0.5.0` 发布

1. **CLI 对齐（`crates/jdeck-cli/src/main.rs`）**
   - 新增 `jdeck-cli ps`：复用 `jvm::list_jvm_processes` 在终端输出 PID、名称、端口、内存与命中 JDK。
   - 新增 `jdeck-cli snapshot export | preview <file> | apply <file> [--mirrors] [--preferences] [--activate]`：复用 `snapshot.rs` 实现无 GUI 脚本化换机迁移。
2. **IDE 配置助手（`src/pages/Installed.tsx`）**
   - 在已安装页提供一键复制：`JAVA_HOME` 路径、VS Code `java.configuration.runtimes` JSON（自动汇总本机全部已登记 JDK 并标记默认项）。
3. **版本同步与门禁**
   - 统一升级版本至 `0.5.0`（根 `Cargo.toml`、`Cargo.lock`、`package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`src/pages/Settings.tsx`）。
   - 保持 `plan/RELEASE_SIGNING.md` 作为未来在线签名热更新预留方案（不引入未缓存 `tauri-plugin-updater`）。
   - 离线门禁全绿：`cargo fmt`、`cargo clippy -D warnings`、`cargo check -p jdeck-core --no-default-features`、`cargo test --workspace`、`npm run typecheck`、`npm test`、`npm run build`。

---

## 三、明确不纳入 `v0.5.0` 的内容

- 不做静默无签名自动更新；
- 不做项目 `build.gradle` / `pom.xml` 的侵入式自动改写；
- 不做常驻后台守护进程来监控文件或轮询进程。
