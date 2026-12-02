# JDeck 项目规划与技术架构文档

> **项目名称**：`JDeck`  
> **Slogan**：*The modern visual control deck for your Java environments.*（现代化的 Java 环境可视化控制台）  
> **目标平台**：Windows (10/11, x64/arm64) & macOS (Apple Silicon / Intel)  
> **项目定位**：轻量、高颜值、跨平台的开源 Java 环境可视化管理工具（核心基于原生 Shim 垫片架构，支持热切换、在线下载与环境体检）

---

## 一、产品定位与核心价值

### 1.1 解决的真实痛点
1. **传统改 `JAVA_HOME` 体验差**：Windows 修改环境变量后已打开的终端/IDE 不生效，必须重启终端；频繁切换容易把 `PATH` 弄脏。
2. **多版本项目维护繁琐**：老项目需要 JDK 8，新项目需要 JDK 17/21/25，缺少轻量级的项目目录自动绑定与可视化管理。
3. **JDK 下载与配置门槛高**：各发行商（Temurin、Oracle、Corretto、GraalVM、Zulu）下载页分散，且 Windows 下常出现 `Oracle\Java\javapath` 抢占 `PATH`、`java` 与 `javac` 版本不一致等经典环境冲突。
4. **现有工具两极分化**：纯 CLI 工具（SDKMAN!/jEnv/mise）对 Windows 原生支持弱或有命令行门槛；大而全的面板（ServBay/FlyEnv）过于沉重；现有开源 GUI 工具大多单平台且缺乏维护。

### 1.2 核心差异化定位
打造类似 Node 圈 `nvm-desktop` 定位的 **Java 生态轻量级桌面管家**：
- **极速热切换**：基于 Rust 编译的原生 Shim 垫片，切换后终端立即生效，无需重启。
- **开箱即用的下载闭环**：接入 Foojay Disco API，一键筛选、下载、SHA-256 校验并安装各主流发行版 JDK。
- **环境体检（Doctor）**：一键诊断并修复 Windows/macOS 常见的 Java 环境变量冲突。
- **常驻托盘/菜单栏**：主窗口做管理与下载，日常切换在系统托盘/菜单栏点两下即可完成。

---

## 二、技术栈选型

| 层级 | 技术选型 | 选型理由 |
| :--- | :--- | :--- |
| **桌面端框架** | **Tauri v2** | 安装包体积小（~5-10MB）、内存占用极低，适合作为常驻系统托盘的工具软件；原生支持多平台构建与 Updater。 |
| **前端界面** | **React 19 + TypeScript + Vite** | 生态成熟、类型安全、开发效率高。 |
| **UI 与样式** | **Tailwind CSS + shadcn/ui + Lucide Icons** | 极简现代桌面质感，原生支持明/暗主题切换与紧凑卡片布局。 |
| **前端状态管理** | **Zustand** | 轻量、无样板代码，适合桌面端本地状态与事件同步。 |
| **后端与底层** | **Rust (Cargo Workspace)** | 同时驱动 Tauri 后端与独立编译的原生 `jdeck-shim` 垫片程序，启动延迟 <1ms，零运行时依赖。 |
| **CI/CD 发布** | **GitHub Actions** | 自动构建 Windows (`.msi`/`.exe`) 和 macOS (`.dmg` universal/arm64/x64) 安装包并发布 Release。 |

---

## 三、核心架构设计

### 3.1 双进程 + Cargo Workspace 分层架构
将核心业务逻辑抽离为独立库 `jdeck-core`，供 GUI（`src-tauri`）、垫片（`jdeck-shim`）和伴生命令行（`jdeck-cli`）复用，实现彻底解耦。

```text
JDeck/
├── plan/                         # 项目规划与设计文档
├── src/                          # React + TypeScript 前端界面
│   ├── components/               # shadcn/ui 基础组件与业务组件
│   ├── pages/                    # Installed / Download / Projects / Doctor / Settings
│   ├── stores/                   # Zustand 状态管理
│   ├── lib/                      # Tauri IPC 调用封装与类型定义
│   └── i18n/                     # 中英双语国际化（V2.0）
├── src-tauri/                    # Tauri v2 主程序后端（Rust）
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/             # 暴露给前端的 Tauri Commands
│   │   └── tray.rs               # 系统托盘 / macOS 菜单栏交互
│   └── tauri.conf.json
├── crates/                       # 独立 Rust 核心库与工具
│   ├── jdeck-core/               # 核心引擎：JDK扫描、配置读写、Foojay API、下载解压、Doctor诊断、跨平台PATH操作
│   ├── jdeck-shim/               # 编译为极轻的 shim 可执行文件（代理 java/javac/jar/javadoc/jshell 等）
│   └── jdeck-cli/                # V2.0：伴生 CLI 工具（jdeck list / use / doctor）
├── Cargo.toml                    # Rust Workspace 根配置
├── package.json
└── .github/workflows/            # 跨平台自动化构建与发布流水线
```

### 3.2 原生 Shim（垫片）热切换机制

```text
用户在终端执行 `java -version`
       │
       ▼
命中系统 PATH 最前方的 `~/.jdeck/shims/java(.exe)`  <-- Rust 编译的极轻垫片（<1ms）
       │
       ▼
jdeck-shim 按以下优先级解析目标 JDK 路径：
  1. 环境变量 `JDECK_JAVA_VERSION`（当前终端会话级临时覆盖）
  2. 向上递归查找当前目录及父目录的 `.java-version` 或 `.jdeck.json`
  3. 匹配 `~/.jdeck/config.json` 中的 `projects` 路径映射表（不污染项目 Git 仓库）
  4. 读取 `~/.jdeck/config.json` 中的 `global_jdk_id`（全局默认版本）
       │
       ▼
将 `JAVA_HOME` 注入子进程环境，透传所有 CLI 参数与标准输入/输出/错误流，
执行真实的 `<目标JDK>/bin/<argv[0]>` 并透传退出码（Exit Code）。
```

**Shim 代理的可执行文件列表**：
- 核心命令：`java`、`javac`、`jar`、`javadoc`、`javap`、`jshell`、`jps`、`jstack`、`jmap`、`jstat`、`keytool`、`jlink`、`jpackage`。
- 实现方式：Windows 下复制/硬链接 `jdeck-shim.exe` 为上述名称（通过 `argv[0]` 识别实际调用命令）；macOS 下使用软链接指向 `jdeck-shim`。

**兼容硬读取 `JAVA_HOME` 的工具（如 IntelliJ IDEA / Maven 独立进程）**：
- 维护一个固定软链 `~/.jdeck/current` -> `<当前激活的 JDK 根目录>`（Windows 下使用 Directory Junction 避免管理员权限弹窗，macOS 下使用 symlink）。
- 提供可选开关：将系统用户级 `JAVA_HOME` 指向 `~/.jdeck/current`，切换时仅更新软链指向并按需广播 `WM_SETTINGCHANGE`。

### 3.3 核心配置文件协议 (`~/.jdeck/config.json`)

```json
{
  "schema_version": 1,
  "global_jdk_id": "temurin-21.0.5-arm64",
  "jdks_dir": "~/.jdeck/jdks",
  "sync_system_java_home": true,
  "proxy": {
    "enabled": false,
    "url": "http://127.0.0.1:7890"
  },
  "jdks": [
    {
      "id": "temurin-21.0.5-arm64",
      "name": "Eclipse Temurin 21.0.5",
      "version": "21.0.5+11",
      "major_version": 21,
      "vendor": "Adoptium",
      "arch": "aarch64",
      "path": "/Users/demo/.jdeck/jdks/temurin-21.0.5/Contents/Home",
      "source": "managed",
      "size_bytes": 324501200
    }
  ],
  "projects": [
    {
      "path": "/Users/demo/workspace/legacy-app",
      "jdk_id": "temurin-8u432-arm64"
    }
  ]
}
```

### 3.4 跨平台适配要点
- **Windows**：
  - 扫描路径：`C:\Program Files\Java`、`C:\Program Files\Eclipse Adoptium`、`C:\Program Files\Microsoft`、`C:\Program Files\Amazon Corretto`、`%USERPROFILE%\.jdks`、`%USERPROFILE%\scoop\apps\*` 以及注册表 `HKLM\SOFTWARE\JavaSoft`。
  - PATH 注入：写入 `HKCU\Environment\Path`（用户级，无需 UAC 提权），确保 `%USERPROFILE%\.jdeck\shims` 位于最前，并调用 Win32 API `SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, ...)` 通知系统刷新。
  - 软链方案：使用 `junction`（目录联接点）创建 `~/.jdeck/current`，无需开启开发者模式或管理员权限。
- **macOS**：
  - 扫描路径：`/Library/Java/JavaVirtualMachines/*.jdk/Contents/Home`、`~/Library/Java/JavaVirtualMachines`、Homebrew Cellar (`/opt/homebrew/opt/openjdk*` & `/usr/local/opt/openjdk*`)、`~/.sdkman/candidates/java`、`~/.jdks`。
  - PATH 注入：以带标记的注释块（`# >>> JDeck initialize >>> ... # <<< JDeck initialize <<<`）安全写入 `~/.zshrc` / `~/.bash_profile`，支持无痕卸载。
  - 架构识别：自动识别 `aarch64` (Apple Silicon) 与 `x86_64` (Intel / Rosetta)。

---

## 四、功能模块与分阶段路线图

### 阶段一：MVP 核心闭环（V1.0）
1. **本地 JDK 扫描与管理（Installed）**
   - 自动探测本地已有 JDK，通过读取 `release` 文件（优先，极快）或执行 `java -version`（兜底）解析精确版本、厂商与架构。
   - 支持手动选择目录导入本地 JDK、打开所在文件夹、复制 `JAVA_HOME`、删除托管 JDK。
2. **Shim 热切换引擎**
   - 自动初始化 `~/.jdeck/shims` 并配置用户级 PATH。
   - 主界面一键切换全局 JDK，终端无需重启即时生效。
3. **系统托盘 / macOS 菜单栏常驻**
   - 托盘菜单展示当前激活版本与所有已安装 JDK 列表，点击即可快速切换，无需唤起主窗口。
4. **在线 JDK 商店（Download）**
   - 接入开源 **Foojay Disco API v3**（`https://api.foojay.io/disco/v3.0/packages`）。
   - 支持按主版本（8 / 11 / 17 / 21 / 25）、发行商（Temurin / GraalVM / Corretto / Zulu / Microsoft / Liberica）、LTS 筛选。
   - 流式下载 + Tauri Event 实时推送进度 + **SHA-256 完整性校验** + 自动解压（`.zip` / `.tar.gz`）并自动识别 macOS `.jdk/Contents/Home` 结构。
   - 支持配置 HTTP / SOCKS5 代理（解决国内网络下载慢问题）。
5. **环境体检中心（Doctor）**
   - 检测 `shims` 目录是否在 `PATH` 最前方。
   - 检测 Windows `C:\Program Files\Common Files\Oracle\Java\javapath` 抢占冲突。
   - 检测 `PATH` 中是否残留多个旧 JDK 路径导致优先级覆盖。
   - 检测 `java` 与 `javac` 实际执行路径是否一致。
   - 检测 macOS Shell 配置文件中的硬编码 `JAVA_HOME` 冲突。
   - 为可自动修复项提供“一键修复”按钮，不可自动修复项给出清晰指引。

### 阶段二：差异化杀手锏（V1.5）
1. **项目级环境绑定（Projects）**
   - 支持拖拽/选择项目文件夹绑定指定 JDK（支持写入全局映射表或生成 `.java-version` 两种模式）。
   - 自动解析项目根目录的 `pom.xml`（`maven.compiler.source`/`java.version`）或 `build.gradle`（`sourceCompatibility`/`toolchain`），智能推荐对应 JDK 版本。
2. **Maven / Gradle 配套管理（可选扩展）**
   - 可视化切换 Maven / Gradle 版本。
   - 可视化切换 Maven `settings.xml` 镜像源（官方源 / 阿里云 / 腾讯云 / 华为云 / 自定义），支持备份恢复。

### 阶段三：生态与工程化打磨（V2.0）
1. **伴生 CLI (`jdeck-cli`)**：支持 `jdeck ls`、`jdeck use <ver>`、`jdeck local <ver>`、`jdeck doctor`。
2. **多语言与主题**：中英双语切换、跟随系统深浅色主题。
3. **自动发布与热更新**：GitHub Actions 跨平台自动构建发布 + Tauri Updater 应用内更新。

---

## 五、界面与交互规划

主窗口尺寸建议 `920 × 620`（最小 `800 × 540`），采用**左侧精简导航栏 + 右侧主内容区**布局：

1. **已安装（Installed）**
   - 顶部状态卡片：高亮显示当前激活的 JDK（大号版本号、发行商徽章、架构标签、路径、一键复制 `JAVA_HOME`、快速验证当前终端生效版本）。
   - 下方列表：卡片式展示所有已安装 JDK，区分「托管安装」与「本地导入」，支持一键启用、打开目录、删除。
2. **下载中心（Download）**
   - 顶部筛选器：主版本 Tabs（All / LTS / 25 / 21 / 17 / 11 / 8）+ 发行商下拉框 + 搜索框。
   - 列表项展示包大小、架构、发行商图标、下载按钮；下载中显示实时速度与百分比进度条，支持取消。
3. **项目绑定（Projects）**
   - 支持拖放区域添加项目目录；列表展示项目名、路径、检测到的推荐版本、当前绑定版本下拉选择器。
4. **环境体检（Doctor）**
   - 顶部体检得分/状态横幅 +「重新检测」按钮。
   - 诊断项列表（绿色通过 / 黄色警告 / 红色错误），每项展开详情并提供「一键修复」。
5. **设置（Settings）**
   - JDK 存储目录、同步系统 `JAVA_HOME` 开关、网络代理配置、开机自启、关闭主窗口时最小化到托盘、主题与语言设置。

---

## 六、开发里程碑与验收标准（V1.0）

| 阶段 | 核心任务 | 验收标准 |
| :--- | :--- | :--- |
| **M1：脚手架与核心扫描** | 初始化 Tauri v2 + React + Cargo Workspace；实现 `jdeck-core` 的配置管理与本地 JDK 扫描解析 | `cargo test` 全部通过；能在当前系统准确扫描出已安装 JDK 的版本、厂商与路径 |
| **M2：Shim 热切换引擎** | 实现 `jdeck-shim` 编译与部署、`PATH` 注入、`current` 软链同步 | 在已打开的终端中，通过切换配置即可让 `java -version` 实时输出新版本，无需重启终端 |
| **M3：核心 UI 与托盘** | 完成 Installed 页面、Settings 页面、系统托盘菜单及 Tauri IPC 联调 | 主窗口和托盘均可正常切换 JDK，状态实时同步，暗黑/浅色模式正常 |
| **M4：在线下载与体检** | 接入 Foojay Disco API 流式下载、SHA-256 校验、自动解压；实现 Doctor 体检引擎与 UI | 可成功在线下载并安装至少一个 OpenJDK 包；Doctor 可准确检测出 PATH 优先级与冲突问题 |
| **M5：跨平台验证与发布** | Win/macOS 边界情况修复、GitHub Actions 构建脚本、`README.md` 文档编写 | CI 自动产出安装包，文档包含架构图与使用说明 |

---

## 七、简历亮点提炼（项目完成后可用）

- **架构设计**：基于 Tauri v2 + Rust Workspace 构建跨平台桌面应用 `JDeck`，采用独立原生 Shim 垫片架构替代传统环境变量修改，实现多终端无感热切换与项目级 JDK 隔离，垫片转发开销 <1ms，安装包体积控制在 10MB 以内。
- **跨平台系统编程**：封装 Windows（注册表探测、用户级 PATH 注入、`WM_SETTINGCHANGE` 广播、Directory Junction）与 macOS（Bundle 结构解析、Shell 配置安全注入、多架构识别）底层差异，内置环境诊断引擎（Doctor）自动检测并修复 PATH 抢占与版本冲突。
- **工程化与体验**：接入 Foojay Disco API 实现流式下载、Tauri Event 进度实时通信、代理支持与 SHA-256 完整性校验；通过 GitHub Actions 实现 Windows / macOS 双平台自动化构建与发布。
