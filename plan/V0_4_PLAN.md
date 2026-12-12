# JDeck v0.4.0 迭代规划与技术设计文档

> **版本目标**：`0.4.0`（高频开发控制台升级：JVM 进程雷达 + Maven 多版本热切换 + `Ctrl/Cmd+K` 命令面板 + 脱敏环境快照换机）  
> **前置基线**：`v0.3.0` 已完成 M1–M11 全部功能与官方网站上线（Rust 118/118 + Node 14/14 测试通过，含双语界面与托盘、Projects、CMD/PowerShell、Maven/Gradle 镜像、伴生 CLI、更新检查及 Windows 全套发布产物）。  
> **核心升级定位**：让 JDeck 从“低频环境切换器”进化为 **“每天写 Java 都会打开的高频运行时与工具链控制台”**。

---

## 一、全局工程约束（所有里程碑必须严格遵守）

1. **零未缓存外部依赖（离线锁死）**：
   - 全程保持 `cargo ... --offline --locked` 编译与测试通过，**严禁引入本地 Cargo / npm 缓存中不存在的新外部 crate 或 npm 包**。
   - 进程探测、命令面板、快照序列化与 Maven 托管均仅使用标准库、系统原生工具及工作区现有依赖。
2. **向后兼容 `v0.1.0`–`v0.3.0` 配置**：
   - `config.json` 保持 `schema_version = 1`，所有新增字段（如 `mavens`、`active_maven_id`、`mavens_dir`、`ProjectBinding.maven_id`）必须带 `#[serde(default)]`。
3. **保护极简 `jdeck-shim` 与中英双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline --locked` 必须持续通过；`jdeck-shim` 不引入重型管理依赖。
   - 所有新增 UI 文案必须同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，保证 `tests/i18n.test.mjs` 100% Key 对齐通过。
4. **安全底线与测试隔离**：
   - 终止进程前必须二次校验目标 PID 仍为 `java`/`javaw` 进程，防止 PID 复用误杀系统或无关进程；
   - 环境快照导出必须**严格脱敏**（绝不导出本机绝对路径、用户名或代理密码）；
   - 严禁修改、放宽或 `#[ignore]` 任何现有 118 项 Rust 测试与 14 项 Node 测试；所有测试必须在隔离目录/受控子进程中执行，绝不干扰宿主机真实进程与配置。

---

## 二、里程碑详细设计（M12 → M14）

### M12：运行中 JVM 进程雷达（JVM Radar）

> **目标**：解决 Java 开发者日常高频痛点——快速定位端口占用、查看各 Java 进程实际使用的 JDK 与启动参数、一键抓取线程快照或终止卡死进程。

#### 1. 后端模块：`crates/jdeck-core/src/jvm.rs`
- **跨平台进程扫描（`list_jvm_processes(store)`）**：
  - **Windows** (`#[cfg(target_os = "windows")]`)：只读调用系统 PowerShell CIM 查询 `Win32_Process`（筛选 `java.exe` / `javaw.exe`）获取 `ProcessId`、`ExecutablePath`、`CommandLine`、`WorkingSetSize`、`CreationDate`，并结合 `netstat -ano -p tcp` 解析该 PID 处于 `LISTENING` 状态的本地 TCP 端口列表。
  - **macOS** (`#[cfg(target_os = "macos")]`)：只读调用 `ps -axo pid=,rss=,args=` 筛选 JVM 进程，结合 `lsof -nP -iTCP -sTCP:LISTEN -F pn` 解析监听端口。
  - **命令行智能解析（纯函数，易于单测）**：
    - 识别 `-jar <app.jar>` 或主类名（跳过 `-X*`、`-D*`、`--add-opens`、`-cp`/`-classpath <arg>` 等标志及其参数），提炼简洁可读的进程显示名；
    - 提取关键内存与业务参数（`-Xmx`、`-Xms`、`-Dspring.profiles.active`、`-Dserver.port`）；
    - 从 `ExecutablePath` 反推 JDK 根目录并与 `store.load()` 中的已安装 JDK 匹配，标注该进程实际运行的 JDK 名称与版本。
- **进程安全操作**：
  - `terminate_jvm_process(pid: u32, force: bool)`：先重新探测确认 `pid` 仍属于 `java`/`javaw` 进程（否则拒绝操作并报错），再执行温和关闭或强制终止（Windows `taskkill /PID <pid>` + 可选 `/F`；macOS `kill -TERM` / `-KILL`）。
  - `capture_thread_dump(store, pid: u32)`：校验 `pid` 为 JVM 进程后，优先使用该进程自身 JDK 的 `jstack`（或 `jcmd <pid> Thread.print`），带 10 秒超时与输出大小上限捕获线程快照，返回文本并支持保存到 `<JDECK_HOME>/dumps/threaddump-<pid>-<timestamp>.txt`。

#### 2. Tauri IPC 与前端页面
- **IPC 命令**：`list_jvm_processes`、`terminate_jvm_process`、`capture_thread_dump`、`save_thread_dump`。
- **前端页面**（`src/pages/Processes.tsx`，加入左侧导航「进程雷达 / Processes」）：
  - 顶部工具栏：搜索过滤（按 PID / 主类 / 端口）、手动刷新、可选 5 秒自动刷新开关（切离页面自动停止定时器）。
  - 进程卡片：展示显示名、PID、监听端口徽章（如 `:8080`）、内存占用（MB）、实际命中 JDK 徽章、关键 `-Xmx` / profile 标签；支持展开查看完整命令行、一键复制命令行、「抓取 Thread Dump」弹窗（查看/复制/保存文件）、「终止进程」二次确认弹窗（支持温和关闭与强制结束）。

#### 3. M12 验收标准
- 单元测试覆盖：Windows/macOS 命令行解析（`-jar`、主类、`-cp`、`-Xmx`、Spring profile）、`netstat`/`lsof` 端口输出解析、非 Java PID 拒绝终止守卫。
- 隔离集成测试：启动一个受控的本地短生命周期探针进程/校验路径，绝不触碰宿主机其他进程。

---

### M13：Maven 多版本安装与 Shim 热切换

> **目标**：补齐构建工具多版本管理闭环，让 `mvn` 享有与 `java` 一致的免重启终端热切换与项目级绑定能力。

#### 1. 配置模型扩展（`crates/jdeck-core/src/model.rs`）
- 新增 `MavenInstall`：`id`、`name`、`version`、`path`、`source`（`managed` / `imported`）、`size_bytes`。
- `Config` 新增带 `#[serde(default)]` 的可选字段：`mavens: Vec<MavenInstall>`、`active_maven_id: Option<String>`、`mavens_dir: Option<PathBuf>`（默认 `<JDECK_HOME>/mavens`）。
- `ProjectBinding` 新增 `#[serde(default)] pub maven_id: Option<String>`。

#### 2. 后端管理与下载（扩展 `crates/jdeck-core/src/maven.rs`）
- **本地导入（`import_maven(store, dir)`）**：校验 `bin/mvn`（Windows 含 `bin/mvn.cmd`）与 `lib/maven-core-*.jar` 解析精确版本号，去重幂等登记；
- **在线目录与安全安装（`maven_catalog` / `install_maven` / `remove_maven`）**：
  - 提供精选稳定版 Apache Maven 目录（如 `3.9.9`、`3.9.8`、`3.8.8`、`3.6.3`，支持官方 Archive 与国内镜像下载地址及对应校验值）；
  - 复用 `transport.rs`（代理、流式进度、取消）+ `sha2`（SHA-256/SHA-512）校验 + `bsdtar` 路径穿越防护解压 + 隔离目录原子提交与回滚；
  - 托管删除遵循与 JDK 相同的边界保护（禁止删除当前激活或被项目绑定的 Maven，导入项移除不删除用户文件）。
- **激活切换（`activate_maven(store, id)`）**：校验目标 Maven 健康后原子更新 `active_maven_id`。

#### 3. Shim 与 CLI 联动
- **`crates/jdeck-shim` 扩展 `mvn` 转发**：
  - 当 `argv[0]` 解析为 `mvn` 时，按优先级解析目标 Maven：`JDECK_MAVEN_VERSION` 环境变量 > 当前项目绑定 `maven_id` > `config.active_maven_id`；
  - 同时按正常 JDK 解析逻辑注入正确的 `JAVA_HOME`，并注入 `M2_HOME` / `MAVEN_HOME`；
  - Windows 下通过 `<SystemRoot>\System32\cmd.exe /c "<maven>\bin\mvn.cmd" <args...>` 完整透传参数、标准流与退出码；macOS 下直接 `exec` `<maven>/bin/mvn`。
- **`crates/jdeck-core/src/shims.rs`**：将 `mvn` 加入 Shim 部署清单与 manifest 允许列表，升级部署无缝平滑。
- **`crates/jdeck-cli`**：新增 `jdeck maven ls`、`jdeck maven current`、`jdeck maven use <id|version>` 子命令。

#### 4. 前端整合
- 在「构建工具 → Maven」Tab 顶部新增「Maven 版本管理」分区：当前激活卡片、已安装列表（一键启用/打开目录/移除）、本地导入按钮、在线安装精选版本弹窗/面板（实时进度与取消），与下方已有的镜像源及本地仓库管理融为一体。

#### 5. M13 验收标准
- 单元测试覆盖：`maven-core-*.jar` 版本解析、导入幂等、激活与删除保护、`mvn` Shim 优先级解析。
- 真实隔离 Shim 转发测试：在同一父进程、同一 `PATH` 下，通过 `mvn` Shim 验证 `3.6.3 → 3.9.9 → 3.6.3` 热切换与 `JAVA_HOME` / `M2_HOME` 准确注入。

---

### M14：全局命令面板 + 脱敏环境快照换机 + `v0.4.0` 发布交付

#### 1. 全局命令面板（`src/components/CommandPalette.tsx`）
- **零新增依赖**：监听全局 `Ctrl+K`（macOS `Cmd+K`）快捷键，同时在左侧边栏底部提供搜索触发按钮（显示快捷键提示徽章）。
- **键盘优先交互**：输入即时模糊过滤、方向键 `↑`/`↓` 循环高亮、`Enter` 执行、`Esc` 关闭、自动滚动聚焦项。
- **覆盖高频指令**：
  - 切换任意已安装 JDK / Maven 版本；
  - 切换 Maven / Gradle 镜像源预设；
  - 快速跳转到任意页面（已安装 / 进程雷达 / 下载中心 / 项目绑定 / 构建工具 / 环境体检 / 设置）；
  - 打开任意绑定项目的目录；
  - 触发重新扫描 / 切换明暗主题 / 切换中英语言。

#### 2. 脱敏环境快照导出与“一键换机”（`crates/jdeck-core/src/snapshot.rs`）
- **严格脱敏导出（`export_snapshot(store, profile_home)`）**：
  - 输出规范 JSON（`schema_version = 1`、`exported_at`、`jdeck_version`）：
    - `jdks`: 仅导出 `{ major_version, vendor, version, arch, is_global }`，**不包含任何本地绝对路径**；
    - `mavens`: 仅导出 `{ version, is_active }`；
    - `mirrors`: `{ maven_preset, gradle_preset }`；
    - `preferences`: `{ theme, language, close_to_tray }`（不导出代理账号密码或私密路径）。
- **导入预览与差异应用（`preview_snapshot` / `apply_snapshot`）**：
  - 导入一份快照 JSON 后，与本机现状做 Diff：
    - 已满足的 JDK / Maven（标记为已就绪，并可自动激活快照中的默认版本）；
    - 本机缺失的 JDK / Maven（列出缺失主版本与发行商，提供「一键前往下载 / 补装」操作）；
    - 待应用的 Maven/Gradle 镜像源预设与界面偏好（用户勾选确认后应用，改前自动走既有备份事务）。
- **前端整合**：在 `Settings` 页面新增「环境快照与换机迁移」卡片（导出 JSON 到文件或剪贴板、导入 JSON 文件预览差异并一键应用）。

#### 3. `v0.4.0` 升级、官网同步与全量打包交付
- 统一升级版本号为 `0.4.0`：`Cargo.toml`、`Cargo.lock`、`package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`src/App.tsx`、`website/src/lib/github.ts`（同步官网兜底版本与新特性文案）；
- 更新 `README.md`、`README_EN.md`、`CHANGELOG.md`、`plan/PROGRESS.md`；
- 全量执行所有质量门禁：
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --offline --locked -- -D warnings`
  - `cargo test --workspace --offline --locked --no-fail-fast`
  - `cargo check -p jdeck-core --no-default-features --offline --locked`
  - `npm run typecheck` && `npm run test` && `npm run build`
  - `npm run web:typecheck` && `npm run web:build`
- 重新构建并校验 `v0.4.0` Windows Release 产物：
  - `node scripts/prepare-shim.mjs`
  - `.\scripts\package-portable.ps1 -Build`
  - `npm run tauri -- build --bundles nsis,msi -- --offline --locked`
  - `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host`
  - 输出 `output/v0.4.0-windows-SHA256SUMS.txt`。

---

## 三、总验收门禁清单（v0.4.0 完成标准）

| 检查项 | 目标 |
| :--- | :--- |
| Rust 质量门禁 | `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings` 零警告 |
| Rust 全量测试 | 原有 118 项 + M12/M13/M14 新增测试 100% 通过，0 failed，0 ignored |
| 精简 Shim 约束 | `cargo check -p jdeck-core --no-default-features --offline --locked` 通过 |
| 前端与官网门禁 | `npm run typecheck`、`npm run test`（含 i18n 与 website 测试）、`npm run build`、`npm run web:build` 全部退出码 0 |
| 发布产物 | `v0.4.0` Windows x64 便携 ZIP + NSIS `.exe` + MSI `.msi` 全部生成且 SHA-256 校验通过 |
