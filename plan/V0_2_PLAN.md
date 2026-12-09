# JDeck v0.2.0（V1.5）迭代规划与技术设计文档

> **版本目标**：`0.2.0`（对应总规划 V1.5 + 伴生 CLI 提前落地）  
> **前置基线**：`v0.1.0` 已完成 M1–M5 核心闭环、63/63 Rust 测试通过、CMD AutoRun 免管理员接入、单实例锁与 Windows 便携包/NSIS/MSI 交付。  
> **核心定位升级**：从“全局 JDK 切换器”升级为 **“项目级隔离 + 全终端打通 + Maven 镜像管家 + 伴生 CLI”的轻量级 Java 工作台**。

---

## 一、全局工程约束（所有里程碑必须严格遵守）

1. **零未缓存外部依赖（离线锁死）**：
   - 全程保持 `cargo ... --offline --locked` 可编译通过，**禁止引入本地 Cargo/npm 缓存中不存在的新外部 crate 或 npm 包**。
   - 仅使用标准库及当前已锁定的工作区依赖（`serde`、`serde_json`、`thiserror`、`fs2`、`winreg`、`windows-sys`、`dirs`、`tempfile` 等）。
2. **向后兼容 `v0.1.0` 配置**：
   - `config.json` 维持 `schema_version = 1`，复用已有的 `projects` 数组与单调 `revision`；新增可选字段必须带 `#[serde(default)]`，确保老用户升级无痛平滑迁移。
3. **不破坏 `jdeck-shim` 极简特性**：
   - `crates/jdeck-shim` 保持关闭 `manager` feature 的极简依赖树，不引入任何新重型依赖。
4. **安全与可回滚底线**：
   - 所有对用户外部文件（PowerShell Profile、`~/.m2/settings.xml`、项目 `.java-version`）的修改，必须遵循：**改前备份到 `<JDECK_HOME>/backups/` → 原子替换 → `compare-before-restore` 卸载/恢复保护**。
   - 所有平台相关逻辑必须清晰隔离在 `#[cfg(target_os = "windows")]` / `#[cfg(target_os = "macos")]` 中，保证双平台 `clippy -D warnings` 零警告。
5. **测试纪律**：
   - 严禁修改、放宽或 `#[ignore]` 任何现有 63 项 Rust 测试与 6 项 Node 测试；每个新模块均需配套单元测试与隔离集成测试，绝不触碰用户真实 `HKLM`、`~/.m2/settings.xml` 或真实 PowerShell Profile。

---

## 二、里程碑详细设计（M6 → M8）

### M6：项目级环境绑定（Projects 页面 + 构建文件智能识别）

> **背景**：`jdeck-shim` 底层已实现 `JDECK_JAVA_VERSION > .java-version/.jdeck.json > config.projects > global_jdk_id` 的完整解析优先级，本阶段补齐项目管理引擎、构建文件解析器与前端可视化界面。

#### 1. 后端模块：`crates/jdeck-core/src/projects.rs`
- **构建文件智能识别（`inspect_project(dir: &Path)`）**：
  - 自动探测项目根目录下的：
    - `pom.xml`（Maven）：解析 `<maven.compiler.release>`、`<maven.compiler.source>`、`<java.version>` 以及 `<configuration>` 内的 `<release>` / `<source>`，自动归一化 `1.8` → `8`；
    - `build.gradle` / `build.gradle.kts`（Gradle）：解析 `JavaLanguageVersion.of(N)`、`sourceCompatibility = JavaVersion.VERSION_XX` / `'17'` / `"17"` / `17`；
    - 现有 `.java-version` 或 `.jdeck.json` 文件声明。
  - 返回 `ProjectInspection`：`path`、`name`（目录名）、`build_system`（`maven` / `gradle` / `unknown`）、`recommended_major: Option<u32>`、`recommendation_source: Option<String>`（例如 `pom.xml (<java.version>)`）、`existing_version_file: Option<String>`。
- **项目绑定管理 API**：
  - `list_projects(store)`：返回已绑定项目列表，并附带每项目录是否存在、对应 JDK 是否仍安装、以及实时的构建文件推荐版本对比状态（`matched` / `mismatch` / `missing_jdk`）。
  - `bind_project(store, path, jdk_id, write_version_file: bool)`：
    - 校验目录存在且为绝对路径、校验 `jdk_id` 存在于已安装列表；
    - 写入 `config.json` 的 `projects` 映射（按规范化路径幂等更新，避免重复条目）；
    - 当 `write_version_file == true`（团队共享模式）时，在项目根目录写入标准 `.java-version`（内容为对应 JDK 主版本号或精确版本，写入前若已有非 JDeck 内容需保留或明确提示）；默认 `false`（无侵入模式，不污染 Git 仓库）。
  - `unbind_project(store, path, remove_version_file: bool)`：从 `config.json` 移除绑定；可选安全清理 `.java-version`。

#### 2. Tauri Commands 与前端 UI
- **IPC 命令**（注册于 `src-tauri/src/commands/mod.rs` & `lib.rs`）：
  - `list_projects`、`inspect_project`、`bind_project`、`unbind_project`
- **前端页面**（`src/pages/Projects.tsx`，加入 `src/App.tsx` 左侧导航栏「项目绑定」）：
  - 顶部添加区：点击按钮调用原生目录选择器选择项目文件夹（实时展示自动识别到的构建系统与推荐 Java 版本），选择要绑定的 JDK + 勾选是否生成 `.java-version`，一键添加。
  - 项目卡片列表：展示项目名、路径、构建系统标签、推荐版本徽章、当前绑定 JDK 下拉切换器、打开目录按钮、解除绑定按钮。
  - **智能对齐体验**：当项目推荐版本（如 Java 17）与当前绑定版本不一致时高亮提示：
    - 若本机已装 Java 17 → 显示「一键对齐到 Java 17」按钮；
    - 若本机未装 Java 17 → 显示「去下载中心安装 Java 17」快捷跳转按钮（跳转并预选该主版本）。

#### 3. M6 验收标准
- 单元测试覆盖：`pom.xml`（`1.8` / `17` / `21`）、`build.gradle` / `build.gradle.kts` 各种写法解析、`bind/unbind` 幂等与去重、`.java-version` 读写。
- 真实 Shim 集成测试：在临时目录 A 绑定 JDK 11、目录 B 绑定 JDK 21，通过真实 `jdeck-shim` 分别在目录 A、目录 B 和未绑定目录 C 执行，验证自动切换与回落全局版本。

---

### M7：Windows PowerShell 全终端接入 + 单实例主窗口唤起

> **背景**：`v0.1.0` 已打通普通 CMD 的免管理员接入，但普通 PowerShell（5.1 / 7+）及 VS Code 默认 PowerShell 终端仍会被系统级 `Machine PATH` 抢占；同时单实例目前二次启动仅静默退出，体验可进一步提升。

#### 1. PowerShell Profile 免管理员一键接入（`crates/jdeck-core/src/terminal/powershell_profile.rs`）
- **探测目标**（Windows 下同时兼容两个主流版本）：
  - Windows PowerShell 5.1：`Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1`
  - PowerShell 7+ (`pwsh`)：`Documents\PowerShell\Microsoft.PowerShell_profile.ps1`
- **托管块格式**（带起止标记，幂等前置 `$env:PATH`）：
  ```powershell
  # >>> JDeck initialize >>>
  $__jdeck_shims = "<JDECK_HOME>\shims"
  if ((Test-Path -LiteralPath (Join-Path $__jdeck_shims "java.exe")) -and -not ($env:PATH.Split(';') | Where-Object { $_.TrimEnd('\') -ieq $__jdeck_shims.TrimEnd('\') } | Select-Object -First 1 -ErrorAction SilentlyContinue | Where-Object { $env:PATH.StartsWith($__jdeck_shims + ";", [StringComparison]::OrdinalIgnoreCase) })) {
      $env:PATH = "$__jdeck_shims;$env:PATH"
  }
  Remove-Variable __jdeck_shims -ErrorAction SilentlyContinue
  # <<< JDeck initialize <<<
  ```
  *(注：实现时用更简洁可靠的 PowerShell 5.1/7 通用写法，例如先判断 `$env:PATH -notlike "$__jdeck_shims;*"` 再前置，避免语法复杂与重复追加。)*
- **安全机制（与 CMD AutoRun 同级标准）**：
  - 安装前完整备份原 Profile 文件到 `<JDECK_HOME>/backups/ps-profile-*.json` 并记录 `ps-integration-receipt.json`；
  - 保留用户原有 Profile 的全部内容与编码（UTF-8）；重复安装幂等；
  - 检测是否指向其他/旧的 JDeck 目录，支持 `replace_other` 更新；
  - 卸载时严格执行 `compare-before-restore`（若块外有用户新编辑，仅安全剥离 `# >>> JDeck initialize >>> ... # <<< JDeck initialize <<<` 托管块，不丢弃用户后续改动）。
- **IPC 与 UI**：
  - `TerminalStatus` 新增 `powershell: PowerShellStatus` 字段；
  - 新增 Tauri Commands：`install_powershell_profile`、`remove_powershell_profile`；
  - 升级 `src/components/TerminalConnection.tsx`：在同一终端接入卡片中清晰并列 **CMD 接入** 与 **PowerShell 接入** 状态及一键安装/卸载按钮；
  - 同步更新 `doctor.rs` 的 `machine-path` 提示文案（区分 CMD / PowerShell 各自的接入状态）。

#### 2. 单实例二次启动唤起已有主窗口
- 保留 `InstanceLock` 排他锁机制（零新依赖）；
- 当 Windows 下第二次启动 `JDeck.exe` 发现 `InstanceLock::try_acquire` 返回 `None` 时：
  - 使用已缓存的 `windows-sys`（`FindWindowW` / `ShowWindow` / `SetForegroundWindow`）查找标题为 `JDeck` 的主窗口；
  - 若找到，将其恢复（`SW_RESTORE` / `SW_SHOW`）并置顶到前台，随后新进程退出码 `0` 正常退出；
  - 非 Windows 平台或未找到窗口时保持安全静默退出。

#### 3. M7 验收标准
- 单元测试覆盖：PowerShell 托管块生成、幂等重复安装、保留用户原有 Profile、剥离托管块保留后续用户编辑、旧目录检测与更新。
- 隔离真实 PowerShell 验证：使用 `powershell.exe -NoProfile -Command` 模拟被 `D:\software_env\jdk21\bin` 抢占的 `$env:PATH`，dot-source 生成的托管块后验证 `Get-Command java` 首项命中 `<isolated>\shims\java.exe` 且两次执行不重复前置。

---

### M8：Maven 镜像源管家 + 伴生 CLI（`crates/jdeck-cli`）+ `v0.2.0` 发布交付

#### 1. Maven 镜像源与本地仓库可视化管家（`crates/jdeck-core/src/maven.rs`）
- **探测能力（`inspect_maven(profile_home)`）**：
  - 自动定位 `~/.m2/settings.xml`（兼容文件尚未创建的场景）；
  - 探测系统中可用的 `mvn` 路径与版本（可选，只读）；
  - 解析当前生效的 `<localRepository>`（缺省展示 `~/.m2/repository`）、当前 `<mirrors>` 中的镜像 ID/URL，以及自动识别是否匹配预设镜像（`official` / `aliyun` / `tencent` / `huawei` / `custom`）；
  - 统计本地仓库目录占用体积（异步/非阻塞计算，避免大仓库卡 UI）。
- **配置修改与安全回滚（`apply_maven_settings` / `restore_maven_backup`）**：
  - 支持一键切换预设镜像源：
    - **官方中央仓库**：移除 JDeck 托管的 `<mirror>`（保留非托管自定义项或安全恢复直连）；
    - **阿里云**：`https://maven.aliyun.com/repository/public`（`<mirrorOf>central</mirrorOf>`）；
    - **腾讯云**：`https://mirrors.cloud.tencent.com/nexus/repository/maven-public/`；
    - **华为云**：`https://repo.huaweicloud.com/repository/maven/`；
  - 支持修改 `<localRepository>`（配合原生目录选择器）；
  - 修改 XML 时**严禁粗暴覆盖整份文件丢弃用户的 `<servers>` / `<profiles>` / `<proxies>`**：
    - 若 `settings.xml` 不存在，生成规范最小模板；
    - 若已存在，仅精准更新/插入由 JDeck 标记注释（`<!-- >>> JDeck mirror >>> ... <!-- <<< JDeck mirror <<< -->`）包裹的 `<mirror>` 节点及 `<localRepository>` 节点，完整保留用户的其他配置；
    - 每次写入前自动备份原文件到 `<JDECK_HOME>/backups/maven-settings-<timestamp>.xml`，原子替换写入，并提供备份列表与一键恢复。
- **前端页面**：
  - 左侧导航新增「Maven」页面（`src/pages/Maven.tsx`）：展示 Maven 状态、镜像源预设卡片单选、本地仓库路径设置与体积显示、保存按钮、备份历史与一键恢复确认弹窗。

#### 2. 伴生轻量 CLI（`crates/jdeck-cli`）
- **工程定位**：
  - 在根 `Cargo.toml` 的 `workspace.members` 中加入 `crates/jdeck-cli`；
  - **零新增外部依赖**：仅依赖 `jdeck-core` 与标准库 `std::env::args()` 手写清晰的子命令路由与帮助信息，编译体积控制在极轻水平。
- **支持子命令**：
  - `jdeck --version` / `jdeck --help`
  - `jdeck ls` / `jdeck list`：表格输出已安装 JDK（标出当前全局 `*` 与当前目录生效项）
  - `jdeck current`：输出当前目录实际解析到的 JDK（含生效来源：`env` / `.java-version` / `project` / `global`）
  - `jdeck use <id-or-major>`：切换全局默认 JDK（支持按精确 ID 或主版本号如 `jdeck use 21` 匹配，自动更新 `config.json` 与 `current` 软链）
  - `jdeck local <id-or-major> [--file]`：为当前工作目录绑定 JDK（默认写入 `config.json` 无侵入映射；加 `--file` 同步生成 `.java-version`）
  - `jdeck projects`：列出所有项目级绑定
  - `jdeck doctor`：终端内彩色/清晰输出 Doctor 体检得分与各项状态
- **部署集成**：
  - 在 `scripts/prepare-shim.mjs` 中顺带构建 `jdeck-cli`（或作为随带可执行文件），由 `shims::deploy` 同步部署 `jdeck(.exe)` 到 `<JDECK_HOME>/shims/`，让已接入终端的用户直接可在终端输入 `jdeck ls` / `jdeck use 21`！

#### 3. `v0.2.0` 版本升级与交付验收
- 统一将版本号升级为 `0.2.0`：`Cargo.toml`（workspace version）、`package.json`、`src-tauri/tauri.conf.json`、`src/App.tsx` 侧边栏版本徽章；
- 更新 `README.md`（补充项目绑定、PowerShell 接入、Maven 管家、CLI 命令表）；
- 更新 `plan/PROGRESS.md` 如实记录 M6–M8 全部验证结果；
- 运行全量质量门禁（`cargo fmt`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings`、`cargo test --workspace --offline --locked --no-fail-fast`、`cargo check -p jdeck-core --no-default-features --offline --locked`、`npm run typecheck`、`npm run build`）；
- 重新打包 `v0.2.0` Windows Release 便携包 + NSIS + MSI 安装包并通过 `verify-bundle.mjs --host` 校验。

---

## 三、总验收门禁清单（v0.2.0 完成标准）

| 检查项 | 目标 |
| :--- | :--- |
| Rust 质量门禁 | `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings` 零警告 |
| Rust 全量测试 | 原有 63 项 + M6/M7/M8 新增测试 100% 通过，0 failed，0 ignored |
| 精简 Shim 约束 | `cargo check -p jdeck-core --no-default-features --offline --locked` 通过，`cargo tree -p jdeck-shim --offline -e normal` 无新增重型依赖 |
| 前端检查 | `npm run typecheck`、`npm run build` 退出码 0 |
| 真实 CLI 验证 | 隔离配置下 `jdeck ls` / `jdeck use` / `jdeck local` / `jdeck current` / `jdeck doctor` 全部退出码 0 |
| 发布产物 | `v0.2.0` Windows x64 便携 ZIP + NSIS `.exe` + MSI `.msi` 全部生成且 SHA-256 校验通过 |
