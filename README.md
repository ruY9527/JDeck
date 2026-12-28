# JDeck

**其他语言 / Other languages:** [English](README_EN.md)

The modern visual control deck for your Java environments.

JDeck 是基于 Tauri v2、Rust 与 React 的 Windows / macOS Java 环境管理工具：把「本机有哪些 JDK、当前用哪一个、哪些项目该用哪一个」这三件事变成可视、可回滚、可脚本化的操作。唯一设计依据为[项目规划](plan/JDeck_Plan.md)与最新正式版发布文档 [`plan/V1_0_PLAN.md`](plan/V1_0_PLAN.md)，逐阶段真实验证结果见[实施进度](plan/PROGRESS.md)，版本演进见 [CHANGELOG](CHANGELOG.md)。

当前版本 `1.0.0`（GA 正式稳定版）：在 `v0.4.0`–`v0.6.0`（JVM 进程雷达、Maven/Gradle 多版本热切换、全局命令面板、全工具链 `.jdeck.json`、含 Gradle 的脱敏环境快照、Unix Shell 接入核心模块与大文件模块化拆分）基础上，补齐 **Unix Shell 桌面端接入 UI**、**项目页导出 `.jdeck.json`**、**Doctor 项目配置校验**、**CLI `status` / `jdk import`** 与 **全仓文档对齐**。

## 能力

- **JVM 进程雷达**：跨平台列出运行中的 Java 进程、监听端口、内存与 `-Xmx` / Spring profile，反推实际使用的 JDK；二次校验后才允许终止，并可调用目标 JDK 的 `jstack` / `jcmd` 抓取线程快照。
- **Maven 多版本**：本地导入、精选版本安全安装（SHA-512 + 流式进度 + 取消）、激活切换与项目级绑定；`mvn` Shim 按 `JDECK_MAVEN_VERSION` > 项目绑定 > 全局激活转发，并注入 `M2_HOME` / `MAVEN_HOME` / `JAVA_HOME`。
- **全局命令面板**：`Ctrl/Cmd+K` 模糊搜索，秒切 JDK / Maven / 镜像、跳转页面、打开项目目录、切换主题语言与运行体检。
- **脱敏环境快照**：导出仅含版本与偏好的 JSON（无路径、用户名或凭据），换机时预览差异并确认应用。
- 扫描和导入本机 JDK，识别版本、厂商、架构与 macOS `.jdk/Contents/Home`。
- 通过原生 Shim 转发 Java 工具，保留参数、二进制标准流、退出码与子进程 `JAVA_HOME`。
- Installed / Settings、原生托盘与系统主题同步。
- Foojay Disco v3 版本 / 厂商 / LTS 筛选，HTTP / SOCKS5 代理，实时下载进度、取消、SHA-256 校验与 ZIP / tar.gz 安装。
- Projects 识别 Maven / Gradle 与本地版本文件，按项目绑定 JDK，支持推荐版本对齐和真实 Shim 自动切换。
- Windows CMD AutoRun 与 PowerShell 5.1 / 7+ Profile 幂等接入；二次启动会唤起已有主窗口。
- **构建工具管家**：Maven 与 Gradle 双 Tab。Maven 切换官方 / 阿里云 / 腾讯云 / 华为云镜像、修改本地仓库并保留其他 XML 配置；Gradle 通过官方 `init.d` 脚本注入镜像，不触碰任何项目的 `build.gradle`，并展示 `caches` 体积、`gradle` 版本与备份清单。
- **中英双语**：零依赖强类型 TypeScript 词典，界面、系统托盘菜单与 Tooltip 随语言设置实时切换（跟随系统 / 简体中文 / English）。
- **应用内更新检查**：经系统 `curl` 读取 GitHub Releases，`semver` 比较版本，按当前 OS / 架构推荐安装包，只有 `https://github.com` 链接可被打开。
- `jdeck` 伴生 CLI 提供 `ls`、`current`、`use`、`local`、`projects`、`doctor`，与 GUI 共享同一配置和文件锁。
- Doctor 检查 PATH、Oracle javapath、java / javac 来源、固定路径和 Shell 配置；用户环境变更支持备份回退。

## 界面速览

| 页面 | 作用 |
| :--- | :--- |
| 已安装 Installed | 当前 JDK 卡片、启用、验证 Shim、导入 / 删除托管安装 |
| 项目环境 Projects | Maven / Gradle 推荐版本、项目级绑定、一键对齐 |
| 下载中心 Download | Foojay 在线筛选、并发限制、进度与取消 |
| 进程雷达 Processes | JVM 进程、端口与参数、线程快照、受控终止 |
| 构建工具 Build tools | Maven 多版本、Gradle / Maven 镜像、仓库与缓存、备份恢复 |
| 环境体检 Doctor | 得分、逐项检查、自动修复与手动指引、环境备份回退 |
| 设置 Settings | 存储目录、终端与桌面、代理、外观与语言、关于与更新 |

## 架构

```mermaid
flowchart TD
  UI[React + TypeScript + Zustand + i18n] -->|IPC| App[Tauri v2 + 原生托盘]
  App --> Core[jdeck-core]
  Shell[终端 Java 命令] --> Shim[jdeck-shim]
  Shim -->|读取配置并选择版本| Java[真实 JDK 子进程]
  Core --> Config[原子配置与环境备份]
  Shim --> Config
  Core --> OS[Windows / macOS 隔离模块]
  Core --> Download[系统 curl / bsdtar + SHA-256]
  Core --> Updater[GitHub Releases + semver]
  Core --> Mirrors[Maven XML / Gradle init.d]
  Core --> Radar[JVM radar + jstack]
  Core --> Snapshot[Sanitized snapshot]
  CLI[jdeck CLI] --> Core
```

`crates/jdeck-core` 包含配置、选择、扫描、下载、项目绑定、Maven / Gradle 配置、更新检查、环境事务与体检；`manager` / `downloads` 功能可关闭。`crates/jdeck-cli` 只使用标准库解析参数并复用 core。`crates/jdeck-shim` 仅启用轻量选择逻辑，不引入 Tauri、网络、哈希、注册表或 GUI 依赖（`cargo check -p jdeck-core --no-default-features` 长期作为门禁）。`src-tauri` 负责桌面生命周期、IPC、后台任务、托盘与事件，前端不直接访问文件系统。

## 开发

需要 Node.js 22+、Rust stable、Windows MSVC C++ Build Tools / WebView2，或 macOS Xcode Command Line Tools。下载与更新检查使用系统自带的 `curl`，解包使用支持 ZIP / tar.gz 的 BSD tar；Doctor 会检查这两个程序是否存在。

```sh
npm ci
cargo fetch --locked
npm run prepare:shim
npm run tauri -- dev
```

Windows 已有本地构建时，可在项目根目录的普通命令窗口运行 `./scripts/start-jdeck.ps1`（加 `-Build` 先重新构建）；`-ProfileDirectory <绝对目录>` 可指定隔离配置。

如果系统拒绝创建 `current` 目录联接：未开启用户 `JAVA_HOME` 同步且不存在旧 `current` 时，桌面启用可只提交 Shim 版本切换，页面持续显示固定路径未就绪。此时 IDE 请直接选择真实 JDK 目录。开启同步、存在旧 `current` 或发生其他错误时仍停止启用并保留原状态；不会要求自动提权或放宽系统权限。

准备脚本只从本地缓存编译 Shim 与 CLI；`beforeDevCommand` / `beforeBuildCommand` 会自动重新准备对应架构的 Shim 与 CLI 并打入资源，安装后的应用无需依赖源码目录。

### 离线门禁

已有依赖时可完全离线验证（`v1.0.0` 的全部产品门禁即此清单）：

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --offline --locked
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked --no-fail-fast
cargo check -p jdeck-core --no-default-features --offline --locked
npm run typecheck
npm test
npm run build
npm run web:typecheck
npm run web:build
```

Windows 汇总验证（默认遇到失败停止；`-ContinueOnFailure` 收集全部结果，最终仍返回非零）：

```powershell
.\scripts\verify-project.ps1
.\scripts\verify-project.ps1 -Online -Proxy http://127.0.0.1:7897
```

### 测试规模

`v0.4.0` 基线为 **137 项 Rust 测试 + 28 项 Node 测试**，全部通过、0 ignored：

| 分组 | 数量 | 覆盖 |
| :--- | ---: | :--- |
| `src-tauri` | 6 | 下载任务注册表、陈旧事件、托盘双语映射 |
| `jdeck-cli` | 8 | 真实二进制子命令与错误退出码 |
| `jdeck-core` 单元 | 107 | 配置、选择、Shim、环境事务、下载、Maven 多版本、Gradle、Updater、JVM 雷达、脱敏快照 |
| `jdeck-core` 集成 | 9 | 真实扫描与配置失败原子性 |
| JVM 守卫 | 2 | 受控非 Java 子进程拒绝终止、dump 隔离落盘 |
| Shim 转发 | 3 | 真实子进程 argv / stdio / 退出码 / `JAVA_HOME` |
| 项目绑定 | 1 | 真实 Shim 多项目切换 |
| Maven 热切换 | 1 | 真实 `mvn` Shim 多版本切换与变量注入 |
| Node | 28 | 启动器架构、进度竞态、桌面 i18n 与官网测试 |

所有会写盘的测试只使用临时目录与隔离注册表键，**不会读写真实的 `~/.gradle`、`~/.m2`、`HKLM` 或用户终端 Profile**。

## 使用

Windows CMD 首次接入与系统 PATH 抢占的处理见 [CMD 接入说明](plan/CMD_INTEGRATION_20261201.md)。应用中“已选择”只表示默认 JDK 已保存；“验证 Shim”检查 JDeck 转发器，不代表其他终端已经修改了 PATH。Installed 提供“打开 Java CMD”和“复制已有 CMD 接入命令”。

1. 打开 Installed，等待扫描或选择目录导入完整 JDK。启用一个版本后，Settings 可初始化用户 PATH。
2. 首次安装 PATH 后，新开终端一次。之后从窗口或托盘切换版本，同一个终端再次执行 `java -version` 即读取新配置。
3. 对直接读取 `JAVA_HOME` 的 IDE，可在 Settings 开启用户 `JAVA_HOME` 同步，并将 IDE 配置指向 `~/.jdeck/current`。已运行程序不会自动刷新继承的环境变量，IDE 自身缓存可能需要重新加载。
4. Download 选择发行商与版本，完成 SHA-256 校验和安装后出现在 Installed；同一时间最多下载两个 JDK。关闭到托盘时下载继续，退出应用会取消任务并清理暂存文件。
5. Projects 添加项目目录后自动识别 Java 推荐版本；默认绑定只写 JDeck 配置，可选写入 `.java-version`。缺少推荐 JDK 时可跳转下载中心并预选主版本。
6. 终端连接页分别管理 CMD 与 PowerShell 5.1 / 7+。Profile 只维护 JDeck 标记块，卸载时保留块外后续编辑。
7. 构建工具页在 Maven / Gradle 之间切换。所有修改先备份到 `JDECK_HOME/backups`，恢复采用 compare-before-restore；Gradle 只写 `init.d/jdeck-mirrors.gradle`，且拒绝覆盖被手工改写或非 JDeck 的脚本。
8. Settings 的「外观与语言」可切换跟随系统 / 简体中文 / English，保存后界面与托盘立即生效；「关于与更新」可检查新版本并打开下载页。
9. CLI 在 Shim 部署后位于 `<JDECK_HOME>/shims/jdeck.exe`（macOS 为 `jdeck`）；`jdeck local <major> --file` 才会写当前项目的版本文件。
10. Doctor 提供可自动修复项与手动处理说明。恢复备份前会检查当前内容是否仍与原操作结果一致，拒绝覆盖后续用户修改。

如果 Windows **机器级 PATH** 中 Java 排在用户 PATH 之前，用户级写入不能改变该顺序。请按 Doctor 指引手动调整机器级项；JDeck 只读写 HKCU 用户变量，不自动覆盖系统 PATH。

Windows 使用 Directory Junction 维护 `current` 并广播 `WM_SETTINGCHANGE`。macOS 使用 symlink，并在 `.zshrc` / `.bash_profile` 写入有起止标记的注释块；写入前保存原始内容。符号链接形式的 Shell 配置文件要求手动整合，避免替换用户链接。

### CLI 命令

`jdeck` 与 GUI 共享同一 `config.json` 与文件锁，可安全并发使用。

| 命令 | 说明 |
| :--- | :--- |
| `jdeck --version` / `jdeck --help` | 版本（读取 `CARGO_PKG_VERSION`）与用法 |
| `jdeck ls` / `jdeck list` | 列出已登记 JDK；标注全局当前与当前目录的实际生效项 |
| `jdeck current` | 显示全局选择与当前目录解析结果 |
| `jdeck use <id\|major>` | 切换全局 JDK |
| `jdeck local <major>` | 仅对当前目录生效（写入 `.jdeck.json` 绑定） |
| `jdeck local <major> --file` | 额外写入 `.java-version`（显式要求时才改项目文件） |
| `jdeck projects` | 列出项目绑定及其推荐版本状态 |
| `jdeck doctor` | 只读环境体检，不修改任何配置 |

## Shim 优先级

| 优先级 | 来源 |
| --- | --- |
| 1 | `JDECK_JAVA_VERSION`，可用 JDK ID 或版本前缀 |
| 2 | 从当前目录向上查找 `.java-version` / `.jdeck.json`；最近目录优先，同目录优先 `.java-version` |
| 3 | 配置文件 `projects` 中匹配最长目录边界的映射 |
| 4 | `global_jdk_id` |

显式版本无匹配时返回错误，避免悄悄使用另一个 JDK。默认数据目录为 `~/.jdeck`；开发时可设绝对路径 `JDECK_HOME` 使用隔离配置。已有 `schema_version: 1` 配置会补齐新字段默认值（`language` 等），`v0.1.0` / `v0.2.0` 配置可直接升级。

## 安全与回滚边界

**下载与安装**：通过系统 TLS 校验，禁止 HTTP 降级；代理配置只保存在本地配置文件。未提供可信 SHA-256 的包会停止安装。归档先校验路径再解压，拒绝目录穿越与越界链接；暂存目录不参与扫描。校验成功且识别出唯一完整、本机架构 JDK 后，才移动到最终目录并原子登记。

**删除**：删除导入项只移除登记。删除托管项要求匹配安装归属记录、受控存储路径和 JDK ID；当前启用或项目绑定的 JDK 无法删除。

**Maven**：只替换 JDeck 标记的 `mirror` 与 `localRepository`，保留 `servers` / `profiles` / `proxies`、未知镜像、注释与 CDATA；恢复前确认文件仍与备份后的状态一致。

**Gradle**：写入 `<GRADLE_USER_HOME 或 ~/.gradle>/init.d/jdeck-mirrors.gradle`，头部固定 `// Managed by JDeck - Gradle mirrors`；脚本被手工改写（与任何预设都不一致）或同名文件非 JDeck 生成时拒绝覆盖；每次写入 / 移除前备份原脚本，原子替换，恢复同样执行 compare-before-restore。

**更新检查**：只请求 `https://api.github.com/.../releases/latest`，复用系统 `curl` 与用户代理配置；不自动下载、不自动替换、不静默安装。`open_external_url` 只接受 `https://` 且主机为 `github.com` 或其子域的链接，凭据 URL 与其余协议一律拒绝。未来启用签名热更新的密钥与 CI 步骤见 [RELEASE_SIGNING.md](plan/RELEASE_SIGNING.md)。

## 构建与发布

```sh
node scripts/prepare-shim.mjs
npm run tauri -- build --bundles nsis,msi -- --offline --locked
node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host
```

Windows 生成 NSIS / MSI，macOS 生成 `.app` / `.dmg`。安装器工具链如 NSIS / WiX 需要首次联网准备，Rust 离线参数不能替代它们。跨架构时设置 `JDECK_BUILD_TARGET` 与 CLI `--target` 为相同值；Apple universal 需安装两个 Rust target，准备脚本调用 `lipo` 合并 Shim。

[GitHub Actions](.github/workflows/desktop.yml) 覆盖 Windows x64 / arm64、macOS arm64 / Intel 的格式、编译、Clippy、全量测试、精简 Shim check、`npm run test`（含 i18n 词典一致性）、前端构建，然后才打包安装器；Windows runner 另外用 `package-portable.ps1 -Build` 产出便携 ZIP，全部随 `v*` 标签进入草稿 Release。签名证书与 Apple notarization 凭据未配置，当前工作流产物为未签名构建。

Windows 便携包（附源码可选）不依赖 NSIS / WiX：

```powershell
.\scripts\package-portable.ps1 -Build -IncludeSource
```

解压到可写目录后双击 `Start-JDeck.cmd`。程序、Shim 与 CLI 资源保持同目录，配置和 WebView 数据在旁边的 data 目录。该产物使用真实 Release 构建，不替代 NSIS/MSI 安装器或 macOS / arm64 验收。

项目使用 [MIT License](LICENSE)。

参考：[Tauri v2 配置](https://v2.tauri.app/reference/config/)、[Gradle init scripts](https://docs.gradle.org/current/userguide/init_scripts.html)、[Foojay Disco API](https://github.com/foojayio/discoapi)、[GitHub Releases API](https://docs.github.com/en/rest/releases/releases)、[GitHub 托管 Runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)。
