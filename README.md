# JDeck

The modern visual control deck for your Java environments.

JDeck 是基于 Tauri v2、Rust 与 React 的 Windows / macOS Java 环境管理工具。唯一设计依据为 [项目规划](plan/JDeck_Plan.md)，实际完成状态与命令结果见 [实施进度](plan/PROGRESS.md)。当前版本号为 `0.2.0`，包含项目级 JDK 绑定、PowerShell 接入、Maven 配置管家与伴生 CLI；macOS 安装包仍需在对应宿主验证。

## 能力

- 扫描和导入本机 JDK，识别版本、厂商、架构与 macOS `.jdk/Contents/Home`。
- 通过原生 Shim 转发 Java 工具，保留参数、二进制标准流、退出码与子进程 `JAVA_HOME`。
- Installed / Settings、原生托盘与系统主题同步。
- Foojay Disco v3 版本 / 厂商 / LTS 筛选，HTTP / SOCKS5 代理，实时下载进度、取消、SHA-256 校验与 ZIP / tar.gz 安装。
- Projects 识别 Maven / Gradle 与本地版本文件，按项目绑定 JDK，支持推荐版本对齐和真实 Shim 自动切换。
- Windows CMD AutoRun 与 PowerShell 5.1 / 7+ Profile 幂等接入；二次启动会唤起已有主窗口。
- Maven 管家切换官方、阿里云、腾讯云、华为云镜像，修改本地仓库并保留其他 XML 配置，支持备份与安全恢复。
- `jdeck` 伴生 CLI 提供 `ls`、`current`、`use`、`local`、`projects`、`doctor`，与 GUI 共享同一配置和文件锁。
- Doctor 检查 PATH、Oracle javapath、java / javac 来源、固定路径和 Shell 配置；用户环境变更支持备份回退。

Updater 和国际化属于后续版本。

## 架构

```mermaid
flowchart TD
  UI[React + TypeScript + Zustand] -->|IPC| App[Tauri v2 + 原生托盘]
  App --> Core[jdeck-core]
  Shell[终端 Java 命令] --> Shim[jdeck-shim]
  Shim -->|读取配置并选择版本| Java[真实 JDK 子进程]
  Core --> Config[原子配置与环境备份]
  Shim --> Config
  Core --> OS[Windows / macOS 隔离模块]
  Core --> Download[系统 curl / bsdtar + SHA-256]
  CLI[jdeck CLI] --> Core
  Core --> Projects[项目绑定与 Maven 配置]
```

`crates/jdeck-core` 包含配置、选择、扫描、下载、项目绑定、Maven 配置、环境事务与体检；`manager` / `downloads` 功能可关闭。`crates/jdeck-cli` 只使用标准库解析参数并复用 core。`crates/jdeck-shim` 仅启用轻量选择逻辑，不引入 Tauri、网络、哈希、注册表或 GUI 依赖。`src-tauri` 负责桌面生命周期、IPC、后台任务和事件，前端不直接访问文件系统。

## 开发

需要 Node.js 22+、Rust stable、Windows MSVC C++ Build Tools / WebView2，或 macOS Xcode Command Line Tools。下载功能使用系统自带的 `curl` 与支持 ZIP / tar.gz 的 BSD tar；Doctor 会检查这两个程序是否存在。

```sh
npm ci
cargo fetch --locked
npm run prepare:shim
npm run tauri -- dev
```

Windows 已有本地构建时，可在项目根目录的常规 PowerShell 中运行 `./scripts/start-jdeck.ps1`；加 `-Build` 可先重新构建。该入口使用正常用户配置，并将程序与资源放入独立的版本目录，避免继续打开之前 `output/desktop-validation-*` 中的旧测试程序。需要明确使用某个隔离配置时传入 `-ProfileDirectory <绝对目录>`。

如果系统拒绝创建 `current` 目录联接：未开启用户 `JAVA_HOME` 同步且不存在旧 `current` 时，桌面启用可只提交 Shim 版本切换，页面持续显示固定路径未就绪。此时 IDE 请直接选择真实 JDK 目录。开启同步、存在旧 `current` 或发生其他错误时仍停止启用并保留原状态；不会要求自动提权或放宽系统权限。原始 Junction 测试继续严格要求真实链接成功。

准备脚本只从本地缓存编译 Shim 与 CLI；`cargo fetch` 需先完成一次。`beforeDevCommand` / `beforeBuildCommand` 会自动重新准备对应架构的 Shim 与 CLI 并打入资源，安装后的应用无需依赖源码目录。

已有依赖时可完全离线验证：

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --offline --locked
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked --no-fail-fast
cargo check -p jdeck-core --no-default-features --offline --locked
npm run typecheck
npm test
npm run build
```

Windows 汇总验证（默认遇到失败停止；可用 `-ContinueOnFailure` 收集全部结果，最终仍返回非零）：

```powershell
.\scripts\verify-project.ps1
.\scripts\verify-project.ps1 -Online -Proxy http://127.0.0.1:7897
```

完整日志位于 `output/verification/<UTC时间>/`。若系统 `rustup.exe` 崩溃，已有 [本地工具链诊断](scripts/resolve-rustup.ps1)，只在项目输出目录准备兼容代理，不替换系统文件。

## 使用

Windows CMD 首次接入与系统 PATH 抢占的处理见 [CMD 接入说明](plan/CMD_INTEGRATION_20261201.md)。应用中“已选择”只表示默认 JDK 已保存；“验证 Shim”检查 JDeck 转发器，不代表其他终端已经修改了 PATH。Installed 提供“打开 Java CMD”和“复制已有 CMD 接入命令”。

1. 打开 Installed，等待扫描或选择目录导入完整 JDK。启用一个版本后，Settings 可初始化用户 PATH。
2. 首次安装 PATH 后，新开终端一次。之后从窗口或托盘切换版本，同一个终端再次执行 `java -version` 即读取新配置。
3. 对直接读取 `JAVA_HOME` 的 IDE，可在 Settings 开启用户 `JAVA_HOME` 同步，并将 IDE 配置指向 `~/.jdeck/current`。已运行程序不会自动刷新继承的环境变量，IDE 自身缓存可能需要重新加载。
4. Download 选择发行商与版本，完成 SHA-256 校验和安装后出现在 Installed；同一时间最多下载两个 JDK。关闭到托盘时下载继续，退出应用会取消任务并清理暂存文件。应用运行期间保留最近 50 个已结束任务；前端重载可恢复结果，旧事件不会回退进度，重试使用独立任务。
5. Projects 添加项目目录后自动识别 Java 推荐版本；默认绑定只写 JDeck 配置，可选写入 `.java-version`。缺少推荐 JDK 时可跳转下载中心并预选主版本。
6. 终端连接页分别管理 CMD 与 PowerShell 5.1 / 7+。Profile 只维护 JDeck 标记块，卸载时保留块外后续编辑。
7. Maven 页面切换镜像或本地仓库；所有修改先备份到 `JDECK_HOME/backups`，恢复采用 compare-before-restore。
8. CLI 在 Shim 部署后位于 `<JDECK_HOME>/shims/jdeck.exe`（macOS 为 `jdeck`）；`jdeck local <major> --file` 才会写当前项目的版本文件。
9. Doctor 提供可自动修复项与手动处理说明。恢复备份前会检查当前内容是否仍与原操作结果一致，拒绝覆盖后续用户修改。

如果 Windows **机器级 PATH** 中 Java 排在用户 PATH 之前，用户级写入不能改变该顺序。请按 Doctor 指引手动调整机器级项；JDeck 只读写 HKCU 用户变量，不自动覆盖系统 PATH。

Windows 使用 Directory Junction 维护 `current` 并广播 `WM_SETTINGCHANGE`。macOS 使用 symlink，并在 `.zshrc` / `.bash_profile` 写入有起止标记的注释块；写入前保存原始内容。符号链接形式的 Shell 配置文件要求手动整合，避免替换用户链接。

## Shim 优先级

| 优先级 | 来源 |
| --- | --- |
| 1 | `JDECK_JAVA_VERSION`，可用 JDK ID 或版本前缀 |
| 2 | 从当前目录向上查找 `.java-version` / `.jdeck.json`；最近目录优先，同目录优先 `.java-version` |
| 3 | 配置文件 `projects` 中匹配最长目录边界的映射 |
| 4 | `global_jdk_id` |

显式版本无匹配时返回错误，避免悄悄使用另一个 JDK。默认数据目录为 `~/.jdeck`；开发时可设绝对路径 `JDECK_HOME` 使用隔离配置。已有 `schema_version: 1` 配置会补齐新字段默认值。

## 下载与删除边界

下载通过系统 TLS 校验，禁止 HTTP 降级；代理配置保存在本地配置文件。未提供可信 SHA-256 的包会停止安装。归档先校验路径再解压，拒绝目录穿越与越界链接；暂存目录不参与扫描。校验成功且识别出唯一完整、本机架构 JDK 后，才移动到最终目录并原子登记。

删除导入项只移除登记。删除托管项要求匹配安装归属记录、受控存储路径和 JDK ID；当前启用或项目绑定的 JDK 无法删除。修改存储目录不会移动旧安装；旧托管项无法证明新目录内归属时会拒绝删除文件。

## 构建与发布

```sh
npm run tauri -- build -- --offline --locked
```

Windows 生成 NSIS / MSI，macOS 生成 `.app` / `.dmg`。安装器工具链如 NSIS / WiX 需要首次联网准备，Rust 离线参数不能替代它们。跨架构时设置 `JDECK_BUILD_TARGET` 与 CLI `--target` 为相同值；Apple universal 需安装两个 Rust target，准备脚本调用 `lipo` 合并 Shim。

[GitHub Actions](.github/workflows/desktop.yml) 包含 Windows x64 / arm64、macOS arm64 / Intel 检查，以及两个 Windows 和三个 macOS 打包任务。只有全部检查通过后才打包；`v*` 标签强制执行真实在线安装验收，并生成草稿 Release，不自动公开发布。签名证书与 Apple notarization 凭据未配置，当前工作流产物为未签名构建，正式分发前需要配置并验证。

准备资源时检查 Shim 与 CLI 的 PE / Mach-O 架构；打包后再次核对资源中的两者与准备结果完全一致，并要求目标平台的安装器全部存在。每个目标随安装器提供独立的 `SHA256SUMS-<target>.txt`。Windows 本地调试二进制可单独检查资源：

```sh
node scripts/verify-bundle.mjs --debug --host --staged-only
```

项目使用 [MIT License](LICENSE)。

Windows 优化 Release 便携包（附源码可选）可直接生成，不依赖 NSIS / WiX 工具链：

```powershell
.\scripts\package-portable.ps1 -Build -IncludeSource
```

解压到可写目录后双击 `Start-JDeck.cmd`。程序、Shim 与 CLI 资源保持同目录，配置和 WebView 数据在旁边的 data 目录；首次接入后 CLI 部署为 `data/profile/shims/jdeck.exe`。该产物使用真实 Release 构建，不替代 NSIS/MSI 安装器或 macOS/arm64 验收。最新逐阶段结果见 [M3–M5 执行核对](plan/M3_M5_STATUS_20261201.md)。

逐里程碑门禁、真实 Shim / PowerShell / CLI 隔离测试和 Windows 发布校验记录见 [实施进度](plan/PROGRESS.md)。Windows arm64、macOS 编译与桌面交互仍需对应宿主或 CI 验证；本地自动化不会写入真实 HKLM、PowerShell Profile 或 Maven settings。

参考：[Tauri v2 配置](https://v2.tauri.app/reference/config/)、[Foojay Disco API](https://github.com/foojayio/discoapi)、[GitHub 托管 Runner](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)。
