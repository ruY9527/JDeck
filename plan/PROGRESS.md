# JDeck 实施进度

唯一权威设计文档：[JDeck_Plan.md](./JDeck_Plan.md)。本文件仅记录实施与验证，不重新定义范围。

更新时间：2026-12-01（Asia/Shanghai）。

## 阶段门禁

| 里程碑 | 状态 | 验收 |
| --- | --- | --- |
| M1：脚手架与核心扫描 | 已完成 | 六项门禁退出码全部为 0；11 项测试通过；实机扫描比对通过 |
| M2：Shim 热切换 | 主体已实现，系统集成验收受限；尚未完成 | 最新全工作区 48 项 Rust 测试中 46 项通过；原先 2 项 HKCU / Junction 系统调用仍被沙箱拒绝；已在同一真实 CMD、同一 PATH 下验证桌面事务 11→21→11 |
| M3：核心 UI 与托盘 | 窗口与主题原生交互已实测；托盘双向联动待验收 | 实际点击 11→21→11、Shim 返回 11、深色主题与恢复 system 保存成功；隔离 Release 设置关闭直接退出并确认退出码 0 |
| M4：在线下载与体检 | 已补齐查询替换取消、进度与任务恢复；在线安装验收阻塞 | 原生 Doctor、原生下载错误页及本地归档链路通过；真实 Foojay 在线安装仍因 DNS 失败停止 |
| M5：跨平台验证与发布 | Windows 优化 Release 与便携包已交付；安装器与跨平台发布待验收 | 5.47 MiB Release exe、约 2.6 MiB 含源码便携 ZIP、真实启动退出和逐文件摘要通过；NSIS DNS 失败；远程 CI / macOS / arm64 未执行 |

## 后续版本索引（`v0.5.0` → `v1.5.0`）

| 版本 | 里程碑 | 核心内容 | 设计文档 |
| --- | --- | --- | --- |
| `v0.5.0` | M15–M17 | Gradle 多版本热切换、安全缓存治理、诊断双语框架、CLI 对齐、VS Code 助手 | [`V0_5_PLAN.md`](./V0_5_PLAN.md) |
| `v0.6.0` | M18–M20 | 全工具链 `.jdeck.json`、Gradle 快照脱敏、Unix Profile 核心、CLI 镜像/缓存/`init`、大 `.rs` 拆解 | [`V0_6_PLAN.md`](./V0_6_PLAN.md) |
| `v0.7.0` | M21–M23 | 桌面端 Unix Shell UI、`.jdeck.json` 导出、Doctor 项目校验、CLI `status` / `jdk import` | [`V0_7_PLAN.md`](./V0_7_PLAN.md) |
| `v0.8.0` | M24–M26 | Doctor 结构化双语详情、项目卡片 `.jdeck.json` 徽章、CLI `env` / `doctor --json` / `status --disk` | [`V0_8_PLAN.md`](./V0_8_PLAN.md) |
| `v0.9.0` | M27–M29 | Doctor 100% 双语收尾、CLI `completions` / `jdk rm`、进程雷达 JDK 筛选、`V1_0_CHECKLIST.md` | [`V0_9_PLAN.md`](./V0_9_PLAN.md) |
| `v1.0.0` | M30–M32 | 首个正式稳定版（GA），冻结 `1.x` 配置/快照/CLI 契约并打 tag `v1.0.0` | [`V1_0_PLAN.md`](./V1_0_PLAN.md) |
| `v1.1.0` | M33–M35 | `src-tauri` 14 条警告清零、Wrapper 精确版本解析、`.sdkmanrc` 兜底、`toolchains.xml` / IDEA 片段 | [`V1_1_PLAN.md`](./V1_1_PLAN.md) |
| `v1.2.0` | M36–M38 | `.sdkmanrc` 三件套对称、Wrapper 对齐 UI、Installed 折叠导出面板、`mirror_probe.rs`、`doctor --strict` | [`V1_2_PLAN.md`](./V1_2_PLAN.md) |
| `v1.3.0` | M39–M41 | `MirrorBenchmark.tsx` 接入 Maven/Gradle、进程雷达内存排序、`.jdeck.json` 一键对齐 | [`V1_3_PLAN.md`](./V1_3_PLAN.md) |
| `v1.4.0` | M42–M44 | `scripts/verify-versions.mjs`、命令面板对齐、`maven/backup.rs` 拆解 | [`V1_4_PLAN.md`](./V1_4_PLAN.md) |
| `v1.5.0` | M45–M46 | CI 接入 `check:versions`、`jdeck-cli projects --json`、补齐本索引 | [`V1_5_PLAN.md`](./V1_5_PLAN.md) |
| `v1.6.0` | M47–M48 | `jdeck-cli ls --json` / `ps --json` 与 Scoop 分发清单模板 | [`V1_6_PLAN.md`](./V1_6_PLAN.md) |
| `v1.7.0` | M49–M50 | `jdeck-cli maven/gradle ls --json` 与 Homebrew Cask 模板 | [`V1_7_PLAN.md`](./V1_7_PLAN.md) |
| `v1.8.0` | M51–M52 | Winget 分发模板与全新 `v1.8.0` Windows 绿色便携包 | [`V1_8_PLAN.md`](./V1_8_PLAN.md) |
| `v1.9.0` | M53–M55 | 全工作区真机回归（**152 Rust + 28 Node 全绿**）、修复 5 处测试导入与 `doctor` 退出码、`verify-all.ps1` | [`V1_9_PLAN.md`](./V1_9_PLAN.md) |
| `v2.0.0` | M56–M58 | CLI 集成测试补齐（**157 Rust + 28 Node 全绿**）、9 项门禁实机通过、`v2.0.0` 便携包与清单对齐 | [`V2_0_PLAN.md`](./V2_0_PLAN.md) |
| `v2.1.0` | M59–M62 | 十项新功能：项目筛选/漂移巡检、Doctor 报告复制、JDK 别名/备注、进程雷达汇总与复制、BuildTools 镜像速览、统一备份管家、数据目录直达、`Ctrl/Cmd+1..7` 快捷键 | [`V2_1_PLAN.md`](./V2_1_PLAN.md) |
| `v2.2.0` | M63–M66 | 十项新功能：JDK 别名/备注编辑 UI 与 CLI、统一备份卡片、项目分组标签、Projects 汇总条、进程 JSON & `-Xms`/`:port`、Download 体积排序、Doctor 健康条、CLI `status --json`/`backups --json` | [`V2_2_PLAN.md`](./V2_2_PLAN.md) |

## 开发环境检查

- `rustc --version`：`rustc 1.100.1 (20ddd0171 2026-11-25)`；host 为 `x86_64-pc-windows-msvc`。
- `cargo --version`：`cargo 1.100.1 (3acc79c0c 2026-11-05)`。
- `node --version`：`v26.13.1`。
- `pnpm --version`：`12.21.0`；`npm --version`：`11.20.0`。
- `cargo tauri --version`：`no such command: tauri`；补充检查 `npm run tauri -- --version` 成功，输出 `tauri-cli 2.13.0`。全局 CLI 位于 `D:\software_env\nvm_link\nodejs\tauri.ps1`；项目本地 `@tauri-apps/cli` v2 尚待安装。
- MSVC Build Tools：`D:\software_env\vs_build_tool`，MSVC `14.51.36231`；Windows SDK `10.0.26100.0`。
- WebView2 Runtime：`158.0.4370.45`。
- 系统 `rustup show`：退出码 `-1073741819`；本轮已验证项目内兼容入口，见下方“第二轮修复”。系统原文件没有被替换。
- 当前目录初始只有规划文件，没有现有 Git 仓库或源码。

## M1 实施记录

- Tauri v2 配置、capabilities、React 19 + TypeScript + Vite + Tailwind v4、shadcn/ui 本地 Button、Zustand 与类型化 IPC。
- Cargo Workspace 先注册 M1 的 core 与 Tauri 壳；`jdeck-shim` 将在 M2 连同真实转发逻辑加入，避免空实现。
- 配置 schema 校验、进程间文件锁、临时文件原子替换、写入前校验，损坏/未知版本配置拒绝覆盖。
- JDK `release` 优先解析，缺失元数据时执行真实 JVM 并设置超时；支持 JDK 8/现代版本和 .jdk Bundle，拒绝纯 JRE。
- Windows 与 macOS 扫描入口按 target_os 隔离；Windows 注册表同时读取 32/64 位视图。
- 目录去重、重复导入幂等、保留托管来源与激活 ID、扫描提示；提供只读实机扫描 example。
- 有针对性的单元/集成测试：版本解析、配置失败原子性、损坏配置、并发写入、Bundle 去重、导入幂等和 JRE 拒绝。
- 初版写入 10 项 Rust 测试；第二轮加入残缺 JDK 回归测试后共 11 项（2 项单元测试、9 项集成测试）。尚未运行到测试执行阶段，不宣称测试通过。
- 原生窗口图标资产齐全，提供无第三方依赖的 PNG/ICO/ICNS 生成脚本。
- 提供 `scripts/verify-m1.ps1`，记录实际退出码与输出、失败立即中断，并提供只读本机扫描命令。
- 未修改规划原文，未执行用户级 PATH、JAVA_HOME、Shell 文件或注册表写入。

### 环境阻塞与验证记录

- `Test-NetConnection registry.npmjs.org -Port 443`：域名解析失败，`False`。
- `Test-NetConnection index.crates.io -Port 443`：域名解析失败，`False`。
- `npm view @tauri-apps/cli version` / `npm view react version`：`ENOTFOUND`，`getaddrinfo ENOTFOUND registry.npmjs.org`。
- 尝试现有本机代理 `127.0.0.1:7897`：连接失败；未更改系统代理配置。
- 未通过门禁前不得标记 M1 完成或进入 M2。

| 实际执行命令 | 结果 | 关键输出 |
| --- | --- | --- |
| `npm install --no-audit --no-fund --fetch-retries=0 --fetch-timeout=10000` | 退出 1 | `ENOTFOUND` / `getaddrinfo ENOTFOUND registry.npmjs.org` |
| `npm install --offline --ignore-scripts --no-audit --no-fund` | 退出 1 | `ENOTCACHED`，缺少 `@radix-ui/react-slot` |
| `cargo check --workspace` | 退出 101 | `failed to get dirs` / `Could not resolve host: index.crates.io` |
| `cargo test --workspace` | 退出 101 | 同上，测试尚未开始执行 |
| `cargo check --workspace --offline` | 退出 101 | `no matching package named dirs found` |
| `cargo test --workspace --offline` | 退出 101 | 同上 |
| `cargo run --offline -p jdeck-core --example scan` | 退出 101 | 同上，Rust 扫描器尚未实际运行 |
| `npm run typecheck` | 退出 1 | `tsc` 不是内部或外部命令（项目依赖未安装） |
| `npm run build` | 退出 1 | 在 typecheck 步骤因缺少 `tsc` 中断 |
| `npm run tauri -- --version` | 退出 0 | `tauri-cli 2.13.0`（当前使用全局 CLI） |
| `cargo fmt --all -- --check` | 退出 0 | 首次有格式差异，执行 `cargo fmt --all` 后复检无输出、通过 |
| `cargo metadata --offline --no-deps --format-version 1` | 退出 0 | 成功解析 core/Tauri 成员与 `scan` example、`config_and_scan` 测试目标；这不等同于编译通过 |
| Node JSON 解析与图标脚本语法检查 | 退出 0 | 所有 5 个 JSON 文件有效；`node --check scripts/generate-icons.mjs` 通过 |
| PowerShell AST 语法检查 | 退出 0 | `PowerShell script syntax OK` |
| `.\scripts\verify-m1.ps1 -InstallDependencies -Offline` | 退出 1 | 正确在依赖阶段因 `ENOTCACHED` 停止，未推进后续阶段 |

完整错误输出保留于 `output/verification/`；可复跑命令与人工验收项目见 [M1_VALIDATION.md](./M1_VALIDATION.md)。阶段脚本首次执行发现单元素 PowerShell 数组被隐式转为字符串的问题，已改为显式 `[string[]]` 并重新验证；其原始失败记录保留于下方。

### 待解除的阻塞

1. 当前执行环境需要能够访问 npm registry 和 crates.io（目前域名解析失败，缓存也不完整）。
2. 成功安装依赖后，重新运行全部门禁；生成真实锁文件并实际启动 Tauri 窗口，核对扫描结果。
3. 当前尚不能宣称 Windows workspace 编译、前端类型检查、本机 Rust 扫描或 macOS 类型检查通过。
4. 系统 `rustup.exe` 仍异常退出，但项目验收已使用验证成功的本地兼容入口；独立原生 Rust 程序也已成功编译运行，不再将其列为项目编译的阻塞。

## 第二轮修复：国内镜像、工具链与扫描健壮性

日期：2026-11-30（Asia/Shanghai）。M1 仍未通过完整验收，M2–M5 未开始。

### 已落实的修改

1. 本轮曾将项目级 npm registry 改为 `https://registry.npmmirror.com/`，Cargo crates.io 改为 `sparse+https://rsproxy.cn/index/`。保留 TLS 和包校验，没有修改用户级全局源。此历史配置已按后续用户选择恢复官方源，见“第三轮修复”。配置依据：[npmmirror 官方说明](https://npmmirror.com/)、[RsProxy 官方说明](https://rsproxy.cn/)。
2. 找到工具链差异：现有 `cargo.exe` 和 `rustc.exe` 是内容一致、可用的 rustup 1.26.0 代理；单独的系统 `rustup.exe` 内容不同且崩溃。新增 `scripts/resolve-rustup.ps1`，校验 SHA-256 一致性后在项目输出目录创建并验证兼容入口，仅用于当前项目预检。
3. `verify-m1.ps1` 增加工具版本、rustup 与格式预检；修复成功命令无输出时 `Tee-Object` 不生成日志、后续 `Get-Content` 报错的问题。实际再次执行已能越过原失败点，在真正缺少依赖时停止。
4. 查明 Azul JDK 15 启动失败的直接原因：`lib/modules` 不存在；清理 JVM 相关环境变量后仍退出 1，排除了这些环境变量导致本次失败的可能。扫描器对 JDK 9+ 增加运行时映像存在性检查，缺失时返回明确错误而不是收录为可用 JDK。新增回归测试覆盖扫描提示、拒绝导入和配置不变。
5. 新增 `scripts/diagnose-network.mjs`，并发检查官方源与国内镜像，保存实际错误码到 `output/verification/network-diagnostics.json`。
6. 更新 [M1_VALIDATION.md](./M1_VALIDATION.md)，加入镜像、网络诊断、本地 Rust 入口与残缺 JDK 的验收方法。

### 本轮真实验证结果

| 验证 | 结果 | 证据 |
| --- | --- | --- |
| 项目内 rustup `--version` / `show` / `target list --installed` | 均退出 0 | rustup `1.26.0`；stable Rust `1.100.1`；target `x86_64-pc-windows-msvc` |
| 独立 Rust 原生编译及运行 | 均退出 0 | `rustc output/toolchain-smoke/main.rs -o output/toolchain-smoke/smoke.exe`；运行输出 `JDeck native Rust toolchain OK`。这仅验证工具链与链接器，不能替代 workspace 编译 |
| `cargo fmt --all -- --check` | 退出 0 | 新增扫描逻辑格式检查通过 |
| `cargo metadata --offline --no-deps --format-version 1` | 退出 0 | core、Tauri、example 与集成测试目标解析成功 |
| 两个 PowerShell 脚本 AST / Node 诊断脚本语法 | 通过 | 无语法错误 |
| `.\scripts\verify-m1.ps1 -InstallDependencies -Offline` | 工具预检全部通过，依赖阶段退出 1 | 实际记录了空输出格式检查的退出 0；随后缺少 `@radix-ui/react-slot`，`ENOTCACHED` |
| 真实 npm 镜像安装 | 退出 1 | `getaddrinfo ENOTFOUND registry.npmmirror.com`；`output/verification/npm-install-mirror.log` |
| 真实 Cargo 镜像 check | 退出 101 | `Could not resolve host: rsproxy.cn`；`output/verification/cargo-check-mirror.log` |
| `cargo check --workspace --all-targets --offline` | 退出 101 | RsProxy 本地索引缺少 `dirs`；仍未进入源码类型检查 |
| `cargo test --workspace --offline` | 退出 101 | 同上；11 项测试尚未执行 |
| `npm run typecheck` / `npm run build` | 均退出 1 | 项目依赖未安装，`tsc` 不可用 |
| `node scripts/diagnose-network.mjs` | Node 退出 2 | 官方 npm、npmmirror、华为 npm、腾讯 npm、官方 crates.io、RsProxy 全部 `ENOTFOUND` |

### 当前结论与遗留项

- 换源已经生效（npm 和 Cargo 的错误中均显示新镜像地址），但本会话终端对国内外这些域名均无法解析。当前问题不能仅靠替换 registry 解决；需要可解析并访问包源的执行环境。
- 检查了现有缓存：Rust 缓存中 46 个 crate，没有 serde/dirs/tauri 等本项目所需核心依赖；npm 缓存虽有历史项目包，但缺少 React 19、Tauri API、Radix Slot、CVA 等必要包，无法完成离线安装。
- 不能声明 M1 的 workspace 编译、11 项测试、前端构建、Tauri 窗口启动或实机 Rust 扫描成功。网络恢复后运行 `scripts/verify-m1.ps1 -InstallDependencies`，继续实际验证并处理届时编译器给出的错误。
- Azul JDK 15 的残缺安装属于本机已有安装问题。本次已修正扫描器对这类目录的处理逻辑；实际 Rust 扫描结果仍需依赖安装完成后验证。健康的 Microsoft JDK 11 可作为 M1 的实机元数据比对基准。

### 本机真实 JDK 基准（直接读取 release 文件）

| 版本 | 厂商 | 架构 | 路径 |
| --- | --- | --- | --- |
| 11.0.16.1 | Microsoft | x86_64 | `C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot` |
| 15.0.10 | Azul Systems, Inc. | x86_64 | `C:\Users\Administrator\.jdks\azul-15.0.10` |

此表是实机验收的比对基准，不是扫描器已经运行成功的声明。

另直接执行两个真实 `java.exe -version`：Microsoft JDK 11 正常输出 `11.0.16.1+1-LTS`；Azul JDK 15 运行失败，提示 `Failed setting boot class path.`。后者的 release 元数据虽存在，运行时健康情况需单独处理；本次没有修改或修复其安装。M2 的真实双版本切换验收需要至少两个可正常启动的 JDK，不能把此 Azul 安装直接当作健康基准。

### 验证执行：dependencies (20261130-113749 UTC)

命令：`npm install--offline`；退出码：`1`。

输出末尾（完整输出：`output/verification/20261130-113749-dependencies.log`）：

```text
Unknown command: "install--offline"

To see a list of supported npm commands, run:
  npm help
```

### 验证执行：dependencies (20261130-113855 UTC)

命令：`npm install --offline`；退出码：`1`。

输出末尾（完整输出：`output/verification/20261130-113855-dependencies.log`）：

```text
npm warn Unknown user config "sass_binary_site". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm warn Unknown user config "home". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm error code ENOTCACHED
npm error request to https://registry.npmjs.org/@radix-ui%2freact-slot failed: cache mode is 'only-if-cached' but no cached response is available.
npm error A complete log of this run can be found in: C:\Users\Administrator\AppData\Local\Packages\openai.codex_2p2nqsd0c76g0\AC\#!sandbox.{***}\npm-cache\_logs\2026-11-30T11_38_55_624Z-debug-0.log
```

### 验证执行：rustc-version (20261130-114947 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-114947-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-114947 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-114947-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-114947 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-114947-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-114947 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-114947-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rustc-version (20261130-115044 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-115044-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-115044 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-115044-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-115044 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-115044-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-115044 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-115044-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-115044 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-115044-rust-format.log`）：

```text

```

### 验证执行：dependencies (20261130-115044 UTC)

命令：`npm install --offline`；退出码：`1`。

输出末尾（完整输出：`output/verification/20261130-115044-dependencies.log`）：

```text
npm warn Unknown user config "sass_binary_site". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm warn Unknown user config "home". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm error code ENOTCACHED
npm error request to https://registry.npmmirror.com/@radix-ui%2freact-slot failed: cache mode is 'only-if-cached' but no cached response is available.
npm error A complete log of this run can be found in: C:\Users\Administrator\AppData\Local\Packages\openai.codex_2p2nqsd0c76g0\AC\#!sandbox.{***}\npm-cache\_logs\2026-11-30T11_50_45_217Z-debug-0.log
```

### 验证执行：rustc-version (20261130-120622 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-120622-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-120622 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-120622-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-120622 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-120622-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-120622 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-120622-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-120622 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-120622-rust-format.log`）：

```text

```

### 验证执行：official-proxy-connectivity (20261130-120622 UTC)

命令：`node --use-env-proxy scripts/diagnose-network.mjs --official-only`；退出码：`2`。

输出末尾（完整输出：`output/verification/20261130-120622-official-proxy-connectivity.log`）：

```text
npm/official: FAILED (EACCES)
cargo/official: FAILED (EACCES)
No usable source for both npm and Cargo. See output/verification/network-diagnostics-proxy.json.
```

## 第三轮修复：官方源 + 本地 7897 代理

日期：2026-11-30（Asia/Shanghai）。按用户最新要求恢复官方源，并使用 `http://127.0.0.1:7897`。

### 已落实

- npm registry 已恢复为 `https://registry.npmjs.org/`；Cargo 已移除 RsProxy source replacement，恢复官方 crates.io。
- `scripts/verify-m1.ps1` 支持 `-Proxy http://127.0.0.1:7897`。运行期间设置通用 HTTP/HTTPS、npm 与 Cargo 的代理变量，退出时恢复原值。
- 代理模式使用 Node `--use-env-proxy` 对两个官方源做预检，错误写入单独的 `network-diagnostics-proxy.json`。本机端口没有写为项目的永久默认代理。
- 更新了 `M1_VALIDATION.md` 的执行入口：`scripts/verify-m1.ps1 -InstallDependencies -Proxy http://127.0.0.1:7897`。

### 实际验证

| 项目 | 结果 |
| --- | --- |
| .NET TCP 连接 `127.0.0.1:7897` | 套接字访问被拒绝：`以一种访问权限不允许的方式做了一个访问套接字的尝试。` |
| curl 经 7897 请求官方 npm / crates.io | 均退出 7，无法连接代理 |
| npm 官方源真实安装，经 7897 | 退出 1：`connect EACCES 127.0.0.1:7897` |
| Cargo 官方源真实 `check --workspace --all-targets`，经 7897 | 退出 101：`Failed to connect ... over proxy 127.0.0.1` |
| 代理模式完整验收脚本 | 版本、rustup 和格式检查通过；官方源代理预检退出 2，两个请求均 `EACCES`；脚本按门禁停止 |
| PowerShell / Node 脚本语法检查 | 通过 |
| Cargo workspace 清单解析 | 退出 0，两个成员正常 |

完整错误分别保存在 `output/verification/npm-install-official-proxy.log`、`cargo-check-official-proxy.log` 和 `network-diagnostics-proxy.json`。

当前已确认的剩余阻塞是本会话执行环境拒绝访问本地代理套接字。此结果不能用于判断宿主机的代理程序是否开启。更改仓库的 registry 或代理变量不能改变本会话的网络访问权限。M1 的依赖安装、完整编译与测试仍未通过，M2–M5 仍未开始。

### 验证执行：rustc-version (20261130-122343 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122343-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-122343 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122343-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-122343 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122343-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-122343 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122343-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-122343 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122343-rust-format.log`）：

```text

```

### 验证执行：official-proxy-connectivity (20261130-122343 UTC)

命令：`node --use-env-proxy scripts/diagnose-network.mjs --official-only`；退出码：`2`。

输出末尾（完整输出：`output/verification/20261130-122343-official-proxy-connectivity.log`）：

```text
npm/official: FAILED (EACCES)
cargo/official: FAILED (EACCES)
No usable source for both npm and Cargo. See output/verification/network-diagnostics-proxy.json.
```

### 验证执行：rustc-version (20261130-122415 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122415-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-122415 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122415-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-122415 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122415-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-122415 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122415-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-122415 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122415-rust-format.log`）：

```text

```

### 验证执行：dependencies (20261130-122415 UTC)

命令：`npm install`；退出码：`1`。

输出末尾（完整输出：`output/verification/20261130-122415-dependencies.log`）：

```text
npm warn Unknown user config "sass_binary_site". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm warn Unknown user config "home". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm error code ENOTFOUND
npm error syscall getaddrinfo
npm error errno ENOTFOUND
npm error network request to https://registry.npmjs.org/@radix-ui%2freact-slot failed, reason: getaddrinfo ENOTFOUND registry.npmjs.org
npm error network This is a problem related to network connectivity.
npm error network In most cases you are behind a proxy or have bad network settings.
npm error network
npm error network If you are behind a proxy, please make sure that the 'proxy' config is set properly.  See: 'npm help config'
npm error A complete log of this run can be found in: C:\Users\Administrator\AppData\Local\Packages\openai.codex_2p2nqsd0c76g0\AC\#!sandbox.{***}\npm-cache\_logs\2026-11-30T12_24_16_303Z-debug-0.log
```

### 验证执行：rustc-version (20261130-122506 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-122506 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-122506 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-122506 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-122506 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-rust-format.log`）：

```text

```

### 验证执行：icons (20261130-122506 UTC)

命令：`node scripts/generate-icons.mjs`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122506-icons.log`）：

```text
Generated JDeck PNG, ICO and ICNS bundle icons.
```

### 验证执行：workspace-check (20261130-122506 UTC)

命令：`cargo check --workspace --all-targets --offline`；退出码：`101`。

输出末尾（完整输出：`output/verification/20261130-122506-workspace-check.log`）：

```text
error: no matching package named `dirs` found
location searched: crates.io index
required by package `jdeck-core v0.1.0 (E:\thesis-code\gemini_env\other_action_solution\JDeck\crates\jdeck-core)`
note: offline mode (via `--offline`) can sometimes cause surprising resolution failures
help: if this error is too confusing you may wish to retry without `--offline`
```

### 验证执行：rustc-version (20261130-122552 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122552-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-122552 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122552-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-122552 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122552-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-122552 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122552-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-122552 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-122552-rust-format.log`）：

```text

```

### 验证执行：dependencies (20261130-122552 UTC)

命令：`npm install`；退出码：`1`。

输出末尾（完整输出：`output/verification/20261130-122552-dependencies.log`）：

```text
npm error   syscall: 'connect',
npm error   address: '127.0.0.1',
npm error   port: 7897,
npm error   type: 'system',
npm error   requiredBy: '.'
npm error }
npm error
npm error The operation was rejected by your operating system.
npm error It's possible that the file was already in use (by a text editor or antivirus), or that you lack permissions to access it.
npm error
npm error If you believe this might be a permissions issue, please double-check the permissions of the file and its containing directories, or try running the command again as root/Administrator.
npm error A complete log of this run can be found in: C:\Users\Administrator\AppData\Local\Packages\openai.codex_2p2nqsd0c76g0\AC\#!sandbox.{***}\npm-cache\_logs\2026-11-30T12_25_53_680Z-debug-0.log
```

## 第四轮：用户要求的 M1 最终验收与离线门禁调整

日期：2026-11-30（Asia/Shanghai）。重新完整读取规划与进度后，先检查了本会话可见的工作区与缓存。

### 本次前置检查

- 当前项目绝对路径：`E:\thesis-code\gemini_env\other_action_solution\JDeck`。
- `node_modules`、`node_modules/typescript/bin/tsc`、项目本地 Tauri CLI、`Cargo.lock`、`package-lock.json` 均不存在。
- `CARGO_HOME` / `RUSTUP_HOME` / `CARGO_NET_OFFLINE` 没有自定义值。默认 Cargo 缓存仍只有 46 个 crate，离线解析明确缺少 `dirs`。
- 在可写的 `E:\workspace` 及当前项目父目录检查同名候选工作区，没有发现另一份已安装依赖的 JDeck。
- 已询问用户宿主机实际安装依赖的项目绝对路径和自定义 CARGO_HOME（如有）；尚不能把宿主机的准备完成声明等同于当前会话已可见依赖。

### 按要求实际执行的六项命令

| 命令 | 退出码 | 真实结果摘要 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 通过 |
| `cargo check --workspace --all-targets --offline` | 101 | `no matching package named dirs found`，未进入源码类型检查 |
| `cargo test --workspace --offline` | 101 | 同上，11 项测试没有执行 |
| `cargo run --offline -p jdeck-core --example scan` | 101 | 同上，无法核对本次实机扫描结果 |
| `npm run typecheck` | 1 | `tsc` 不可用，项目依赖未安装 |
| `npm run build` | 1 | 在 typecheck 步骤因缺少 `tsc` 失败 |

每项完整输出保存为 `output/verification/m1-requested-*.log`，结构化退出码记录于 `output/verification/m1-requested-results.json`。上述命令按用户给定顺序执行，没有因为网络预检中止六项结果的采集。

### 安装路径与脚本修正

- 按用户要求首先尝试 7897 代理入口，当前会话仍返回 `EACCES`。
- 随后不带 `-Proxy` 直连执行安装，npm 实际请求官方源返回 `getaddrinfo ENOTFOUND registry.npmjs.org`。
- 已移除 `verify-m1.ps1` 的强制网络预检。代理/直连入口直接尝试实际依赖安装；`-Offline` 入口完全跳过网络诊断并显式把 `--offline` 传给全部 Cargo 编译、测试和扫描命令。
- 验收顺序调整为格式 → workspace check → workspace test → 实机扫描 → typecheck → build；辅助 CLI 版本检查放在六项之后。
- 更新后的 `verify-m1.ps1 -Offline` 已实际执行：格式、工具与图标检查成功，然后在真实 Cargo 离线编译步骤因缺少 `dirs` 退出 101。这证明门禁已不再受网络预检影响。
- PowerShell AST 语法检查通过，文档 `M1_VALIDATION.md` 已同步更新。

### 阶段结论

M1 仍有五项实际验收命令未通过，不能标记为“已完成”。当前没有获取到新的编译器源码/API/类型错误，阻塞仍是缺少实际依赖和受限联网。M2 必须在 M1 全部通过后开始，因此本次未创建 shim crate、未引入新 crate、未进行系统 PATH/JAVA_HOME/注册表写入。

### 验证执行：rustc-version (20261130-124854 UTC)

命令：`rustc --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-rustc-version.log`）：

```text
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：cargo-version (20261130-124854 UTC)

命令：`cargo --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-cargo-version.log`）：

```text
cargo 1.100.1 (3acc79c0c 2026-11-05)
```

### 验证执行：node-version (20261130-124854 UTC)

命令：`node --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-node-version.log`）：

```text
v26.13.1
```

### 验证执行：rustup-show (20261130-124854 UTC)

命令：`E:\thesis-code\gemini_env\other_action_solution\JDeck\output\toolchain\rustup.exe show`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-rustup-show.log`）：

```text
Default host: x86_64-pc-windows-msvc
rustup home:  C:\Users\Administrator\.rustup

stable-x86_64-pc-windows-msvc (default)
rustc 1.100.1 (20ddd0171 2026-11-25)
```

### 验证执行：rust-format (20261130-124854 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-rust-format.log`）：

```text

```

### 验证执行：icons (20261130-124854 UTC)

命令：`node scripts/generate-icons.mjs`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-icons.log`）：

```text
Generated JDeck PNG, ICO and ICNS bundle icons.
```

### 验证执行：workspace-check (20261130-124854 UTC)

命令：`cargo check --workspace --all-targets --offline`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-workspace-check.log`）：

```text
    Checking getrandom v0.3.4
    Checking tauri-utils v2.11.0
    Checking webview2-com v0.39.1
    Checking wry v0.58.2
    Checking tauri-runtime v2.13.0
    Checking tauri-runtime-wry v2.13.0
   Compiling tauri-build v2.8.0
   Compiling tauri-codegen v2.8.0
   Compiling tauri v2.13.0
   Compiling jdeck v0.1.0 (E:\thesis-code\gemini_env\other_action_solution\JDeck\src-tauri)
   Compiling tauri-macros v2.8.0
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 22.74s
```

### 验证执行：workspace-test (20261130-124854 UTC)

命令：`cargo test --workspace --offline`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-workspace-test.log`）：

```text
   Doc-tests jdeck_app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests jdeck_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

### 验证执行：real-jdk-scan (20261130-124854 UTC)

命令：`cargo run --offline -p jdeck-core --example scan`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-real-jdk-scan.log`）：

```text
      "major_version": 11,
      "vendor": "Microsoft",
      "arch": "x86_64",
      "path": "C:\\Program Files\\Microsoft\\jdk-11.0.16.101-hotspot",
      "source": "imported",
      "size_bytes": 306407103
    }
  ],
  "warnings": [
    "C:\\Users\\Administrator\\.jdks\\azul-15.0.10: Incomplete JDK 15.0.10: C:\\Users\\Administrator\\.jdks\\azul-15.0.10\\lib/modules is missing; reinstall the complete JDK"
  ]
}
```

### 验证执行：typecheck (20261130-124854 UTC)

命令：`npm run typecheck`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-typecheck.log`）：

```text
npm warn Unknown user config "sass_binary_site". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm warn Unknown user config "home". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.

> jdeck@0.1.0 typecheck
> tsc --noEmit

```

### 验证执行：frontend-build (20261130-124854 UTC)

命令：`npm run build`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-frontend-build.log`）：

```text
> jdeck@0.1.0 typecheck
> tsc --noEmit

vite v6.4.6 building for production...
transforming...
✓ 1594 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                   0.47 kB │ gzip:  0.33 kB
dist/assets/index-Q4TV8nWv.css   14.85 kB │ gzip:  3.81 kB
dist/assets/index-BDMfRMXf.js   269.52 kB │ gzip: 84.27 kB
✓ built in 2.09s
```

### 验证执行：tauri-version (20261130-124854 UTC)

命令：`npm run tauri -- --version`；退出码：`0`。

输出末尾（完整输出：`output/verification/20261130-124854-tauri-version.log`）：

```text
npm warn Unknown user config "sass_binary_site". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.
npm warn Unknown user config "home". This will stop working in the next major version of npm. See `npm help npmrc` for supported config options.

> jdeck@0.1.0 tauri
> tauri --version

tauri-cli 2.13.0
```

## M1 最终验收通过（2026-11-30，Asia/Shanghai）

宿主机准备的 node_modules、两份锁文件和 420 个 crate 缓存现已在本会话可见。修复 `scan.rs::parse_probe` 的 E0282：为中间变量显式标注 `BTreeMap<String, String>`。

实际执行 `scripts/verify-m1.ps1 -Offline`，所有检查退出码为 0：

| 命令 | 退出码 | 输出摘要 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 无格式差异 |
| `cargo check --workspace --all-targets --offline` | 0 | Finished dev profile；Tauri 2.13.0 与 core 编译通过 |
| `cargo test --workspace --offline` | 0 | core 单元测试 2/2、集成测试 9/9；总计 11 项，无失败 |
| `cargo run --offline -p jdeck-core --example scan` | 0 | 收录 Microsoft 11.0.16.1 与 Oracle 21+35-2513；拒绝残缺 Azul 15.0.10 |
| `npm run typecheck` | 0 | tsc 无错误 |
| `npm run build` | 0 | Vite 6.4.6，1594 modules，生产构建成功 |
| `npm run tauri -- --version` | 0 | tauri-cli 2.13.0 |

实机核对：Microsoft 路径为 `C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot`；Oracle JDK 21 路径为 `D:\software_env\jdk21`；Azul 目录未出现在 jdks 列表，warnings 明确包含 `lib/modules is missing`。完整日志由验收脚本记录在 `output/verification/`，本文件已追加每条命令的真实输出末尾。

M1 标记为“已完成”。现在启动 M2。后续实现只使用已经缓存的依赖，全部 Cargo 命令维持 offline 模式。此前网络失败记录属于历史状态，不再作为当前验收阻塞。

### M2 验证：format (20261130-131630-658 UTC)

命令：`cargo fmt --all -- --check`；退出码：`0`。

完整日志：`output/verification/20261130-131630-658-m2-format.log`。

```text

```

### M2 验证：check (20261130-131630-658 UTC)

命令：`cargo check --workspace --all-targets --offline`；退出码：`0`。

完整日志：`output/verification/20261130-131630-658-m2-check.log`。

```text
    Checking jdeck-core v0.1.0 (E:\thesis-code\gemini_env\other_action_solution\JDeck\crates\jdeck-core)
    Checking jdeck v0.1.0 (E:\thesis-code\gemini_env\other_action_solution\JDeck\src-tauri)
    Checking jdeck-shim v0.1.0 (E:\thesis-code\gemini_env\other_action_solution\JDeck\crates\jdeck-shim)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.15s
```

### M2 验证：clippy (20261130-131630-658 UTC)

命令：`cargo clippy --workspace --all-targets --offline -- -D warnings`；退出码：`0`。

完整日志：`output/verification/20261130-131630-658-m2-clippy.log`。

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.85s
```

### M2 验证：tests (20261130-131630-658 UTC)

命令：`cargo test --workspace --offline --no-fail-fast`；退出码：`101`。

完整日志：`output/verification/20261130-131630-658-m2-tests.log`。

```text
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s

   Doc-tests jdeck_app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests jdeck_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p jdeck-core --lib`
```

## M2 实施结果（2026-11-30，Asia/Shanghai）

### 架构与功能

- 新增 `crates/jdeck-shim`；core 通过 `manager` feature 隔离管理功能。独立 release Shim 关闭 manager，复用 model/selection；正常依赖树没有 Tauri、dirs、tempfile、fs2、winreg、windows-sys 或下载客户端。
- 完整选择优先级：环境变量 → 最近的 `.java-version` / `.jdeck.json` → 最长匹配项目路径 → 全局 ID；数字版本排序；显式无效选择报错，不悄悄回退。
- 原生 argv（含空参数、引号、中文、非 Unicode OS 字符串）与二进制 stdin/stdout/stderr、子进程 JAVA_HOME、退出码完整透传；Windows 测试覆盖退出码 301。macOS 使用 exec；Windows 按卷/文件 ID 检查硬链接递归，避免递归启动自身。
- 实现 13 个工具的 Shim 部署、更新与幂等检查，未知用户文件保护。Windows 硬链接优先、复制兜底；macOS 相对 symlink。
- 实现 current 暂存/回退事务；拒绝覆盖真实目录；激活失败保留旧配置及用户数据；环境同步失败执行回退，保留具体错误与备份位置。
- Windows 仅操作 HKCU 用户环境，保留 PATH 的类型及未展开变量，保留无关项；调用 WM_SETTINGCHANGE 广播。macOS 带标记 Shell 块、真实文件原子替换、先备份、保留文件模式，重复执行不追加重复块。
- 环境备份恢复使用 compare-before-restore，保护用户后续修改；可重复恢复；Unix 备份文件使用 0600。
- 新增完整宿主机入口 `scripts/verify-m2.ps1` 和说明 `plan/M2_VALIDATION.md`；系统测试没有被 ignore 或改为假通过。
- 全部依赖和构建使用 offline。外部缓存仍为 420 个 crate（另有原始历史缓存 46 个），没有引入未缓存的外部 crate。

### 本轮真实命令与结果

| 命令/验证 | 退出码 | 输出摘要 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 无格式差异 |
| `cargo check --workspace --all-targets --offline` | 0 | 三个 workspace 成员及所有测试/example 目标通过 |
| `cargo clippy --workspace --all-targets --offline -- -D warnings` | 0 | 无警告；修复了已有测试中不必要的 clone |
| `cargo test --workspace --offline --no-fail-fast` | 101 | 总计 27 项：25 passed，2 failed；0 ignored、0 filtered |
| `cargo check -p jdeck-core --no-default-features --offline` | 0 | 精简 core 可独立编译 |
| `cargo build --offline -p jdeck-shim --release` | 0 | Windows x64 release 二进制 398848 字节，约 390 KiB |
| `cargo test -p jdeck-shim --offline` | 0 | 三项真实子进程转发测试全部通过 |
| `cargo test -p jdeck-core --offline --test config_and_scan` | 0 | 原有 9 项 M1 集成测试全部通过；加上 scan 的 2 项单元测试，原 11 项保持通过 |
| `cargo run --offline -p jdeck-core --example shim_hot_switch -- <release-shim> <Microsoft11> <Oracle21>` | 0 | 一个父进程、同一 PATH，真实 Java 11.0.16.1 → 21 → 11.0.16.1；java.home 分别准确指向两个安装目录 |
| `npm run typecheck` | 0 | tsc 通过 |
| `npm run build` | 0 | Vite 6.4.6，1594 modules，生产构建通过 |
| M2 PowerShell 脚本 AST 检查 | 0 | 无语法错误 |

完整宿主机验收入口已真实执行，在 tests 步骤按门禁停止；本次日志前缀为 `output/verification/20261130-131630-658-m2-`。Release 与实机热切换日志为 `m2-shim-release.log`、`m2-real-hot-switch.log`。热切换打印的 117–180 ms 包含 JVM 启动，不宣称这是纯 Shim 开销，也不宣称已达成 <1ms 启动目标。

### 两项未通过的系统集成验证

1. `shims::tests::current_link_can_commit_rollback_and_reject_real_directories`：在独立临时目录调用 `FSCTL_SET_REPARSE_POINT` 创建 Junction，操作系统返回 `PermissionDenied / os error 5`。错误发生在实际 DeviceIoControl 调用，不是网络预检。
2. `environment::backend::tests::registry_roundtrip_in_isolated_user_test_key`：创建 `HKCU\Software\JDeckTests\<unique-id>` 时返回 `PermissionDenied / os error 5`；未执行到 PATH 值的写入。该测试不操作真实 `HKCU\Environment`。

两项失败均来自当前 AppContainer/沙箱对原生系统操作的访问拒绝。本会话没有尝试更改系统权限或通过其他执行方式绕过限制。其余 25 项（含真实 Shell 文件备份/恢复、外部编辑保护、优先级、部署升级、真实进程 argv/stdio/退出码等）通过。

**阶段结论：M1 已完成；M2 主体实现已落地，但不能标记 M2 验收完成。** 需要在允许上述原生操作的 Windows 宿主机运行完整 `verify-m2.ps1`（命令见 M2_VALIDATION.md），验证两项测试及 `--with-current` 的真实 11→21→11 事务。当前成功的实机热切换采用隔离配置与真实 Shim，未覆盖 current/Junction 或真实用户环境写入，因此不把该成功当作全部系统集成成功。

macOS 原生编译、Shell 登录行为与 symlink 实机运行仍须在 macOS 主机验证；当前只验证了跨平台纯逻辑与实际 Shell 文件读写代码。未推进 M3。

## M3 实施与验证（2026-11-30）

按用户最新“继续完成 M3/M4/M5”指令推进独立实现，保留 M2 两项系统调用权限阻塞，不伪造前置验证通过。

已实现 Installed 的激活卡片、导入目录选择、切换、验证、复制、打开目录、受控移除；Settings 的存储目录、HTTP/SOCKS5 配置、用户 JAVA_HOME 开关、登录启动、关闭到托盘和系统/深浅主题；Tauri v2 原生托盘菜单、窗口关闭逻辑、主窗口/托盘状态事件同步。配置新增默认兼容字段与单调 revision，前端拒收旧事件。管理 API 保留用户导入文件、保护活跃/项目绑定项，托管删除采用隔离后提交与回退。

实际执行 cargo check --workspace --all-targets --offline、npm run typecheck、npm run build 均退出 0；前端 1597 modules 构建成功。增加了设置持久化、revision、非法代理拒绝、导入记录移除保护测试。Clippy 首次报告测试模块位置问题，已修正并复验。新增平台选择目录与登录启动实现按 target_os 隔离。

当前为“主体实现，真实桌面联调/系统调用验收待完成”，不把编译通过等同于托盘和用户环境操作已实测。开始 M4 的真实 Foojay/下载/体检闭环。为了复用系统 TLS 和已缓存依赖，网络与 zip/tar.gz 解包采用平台自带 curl/bsdtar，Rust 负责调用、取消、SHA-256、路径校验和事务提交；不依赖未缓存的 TLS 或 ZIP crate。

## M3–M5 本轮收口（2026-11-30，Asia/Shanghai）

按用户最新“继续完成 M3 和 M4 以及 M5”指令，推进各阶段可独立实现的代码、验证和文档；保留前置阶段的真实阻塞，不将其改成通过，也不将本轮状态描述为 V1.0 已全部验收完成。

### M3 最终落地

- Installed：当前 JDK 卡片、导入目录选择、启用、复制 JAVA_HOME、打开目录、通过真实 Shim 验证版本、导入记录移除与托管安装删除确认。当前 / 项目绑定 JDK 不允许删除，导入记录移除不删用户文件。
- Settings：存储目录、HTTP / HTTPS / SOCKS5 代理、用户 JAVA_HOME 同步、系统 / 深浅主题、关闭到托盘、用户登录启动。保留已有配置默认值，使用单调 revision 防止旧事件覆盖新状态，设置草稿不会被后台事件覆盖。
- 原生 Tauri v2 托盘：JDK 选中菜单、显示窗口、设置导航、退出；窗口与托盘使用相同激活逻辑，成功后广播 `config-changed`，失败保留原配置并显示错误。
- 原生目录选择、打开目录、登录启动按 Windows / macOS 模块隔离。退出会先取消下载 / 查询，等待原生子进程收尾。关闭到托盘时后台任务继续。
- 已实际构建嵌入前端的 Windows 二进制，并在窗口枚举中观察到 `JDeck` 窗口（测试配置位于 `output/desktop-smoke/profile`）。获取该窗口并自动点击时，桌面应用授权等待超时，尚未完成窗口 / 托盘联动实测。没有借助 UI 绕过 HKCU、Junction 或网络限制。

### M4 最终落地

- 真实请求 `https://api.foojay.io/disco/v3.0/packages` 和 `/ids/{id}`，版本、LTS、发行商、OS、架构与 ZIP / tar.gz 条件均参与查询；六家发行商入口已接入 Download 页面，空结果和网络失败均有真实状态与重试。
- 使用绝对路径的系统 curl，复用系统 TLS 与证书验证；禁止 HTTP 降级，不使用 `--insecure`。代理配置应用于目录查询、元数据、校验文件和下载；关闭代理时显式覆盖进程代理环境。SHA-256 使用已缓存的 `sha2 0.11.2`，没有联网拉取新 crate。
- 以文件长度与 HTTP 响应头持续更新下载字节、总量和速度，通过 Tauri `download-progress` 事件推送。最多两个下载，阻止同包并发；进程取消由 Rust 管理并 kill / wait 原生子进程，临时文件由 RAII 清理；最终安装提交前检查取消，事务提交阶段完成登记或回滚。
- 流式 SHA-256 必须与发布方值一致；缺少 SHA-256、内容不一致或解包异常均不登记。归档在解压前验证路径，解压期间检查展开规模，解压后验证路径 / 链接仍在隔离目录内，拒绝特殊文件、目录穿越与超限内容。
- ZIP / tar.gz 使用系统 bsdtar 解包；识别 macOS `.jdk/Contents/Home`，要求唯一完整、本机架构 JDK。暂存目录位于 `.jdeck-staging`，扫描器显式排除暂存与删除隔离目录；安装 / 扫描 / 删除以操作锁协调，并检查下载期间存储设置变更。
- 安装先移动到受控目录、写入归属记录再原子登记；错误只清理本次创建的受控目录。托管删除校验目录边界和归属，先隔离、登记成功后清理，失败可回滚移动。
- Doctor 区分用户持久化 PATH 与应用继承的 PATH，检查 Shim、Oracle javapath、重复 Java 目录、java / javac 解析后路径、current 与 Shell 外部 JAVA_HOME 赋值。自动修复只使用已有用户级事务；系统 PATH 冲突、当前进程旧 PATH 和用户 Shell 指令提供手动指引。
- Doctor 可列出环境备份并恢复，保留 compare-before-restore 防覆盖保护。Windows 只操作 HKCU；macOS 标记块修改前保存原始内容与权限，不删除用户的硬编码指令。
- 新测试覆盖真实 ZIP / tar.gz、恶意 tar 预拒绝、SHA-256、正在运行的原生进程取消、暂存隔离、Doctor、设置与删除边界。核对 Foojay 官方响应时发现同一包同时有 `major_version` 与 `jdk_version`：移除错误的 serde alias，并添加对应协议回归测试；这不是已完成实时 API 验收的证明。

### M5 最终落地

- `scripts/prepare-shim.mjs` 仅用现有缓存编译对应目标的 release Shim，支持 Apple universal 的双目标构建及 lipo；前后端构建 hook 自动准备资源。Tauri v2 `bundle.resources` 将 Shim 放到资源根目录，部署不依赖开发源码路径。
- `.github/workflows/desktop.yml`：Windows x64 / arm64、macOS arm64 / Intel 四类原生检查；五组 NSIS / MSI / app / dmg 打包；另含真实 Microsoft JDK 17 → 21 → 17 与 `current` 联动命令。在线 Temurin 安装可通过 workflow_dispatch 启用。只有全部检查通过才打包，`v*` 标签只创建草稿 Release。
- `README.md` 已包含架构图、开发与离线验证、首次 PATH 初始化、Shim 优先级、环境回退、下载 / 删除边界、平台要求及构建说明。`plan/M3_M5_VALIDATION.md` 提供宿主机原生验收清单。
- 新增 `scripts/verify-project.ps1`：默认失败停止；`-ContinueOnFailure` 收集全部结果但最后仍失败退出；保存逐条原始日志和准确退出码。已修复 Windows PowerShell 5 将 Cargo 正常 stderr 误判为终止错误的问题，兼容现有 PowerShell 7。
- 没有连接远程 Git 仓库，未触发 Actions、未提交或发布 Release。签名 / notarization 未配置，Windows arm64 与所有 macOS 目标仍需原生 runner 实测。

### 最后一轮真实命令结果

总入口：`.\scripts\verify-project.ps1 -ContinueOnFailure`。日志目录：`output/verification/20261130-142620-481/`，完整清单为该目录的 `results.json`。脚本因真实测试失败返回非零，未忽略任何系统测试。

| 命令 | 实际退出码 | 输出摘要 |
| --- | --- | --- |
| `node scripts/prepare-shim.mjs` | 0 | Windows x64 release Shim 403456 字节；资源已准备 |
| `cargo fmt --all -- --check` | 0 | 格式通过 |
| `cargo check --workspace --all-targets --offline --locked` | 0 | 全工作区与全部目标通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | 101 | 合计 39 项：37 passed、2 failed、0 ignored、0 filtered；core 25/27、集成 9/9、Shim 3/3 |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 0 | 最小核心仍可独立检查 |
| `cargo run --offline --locked -p jdeck-core --example scan` | 0 | Microsoft 11 与 Oracle 21 收录；Azul 15 缺少 lib/modules 被拒绝并提示 |
| `npm run typecheck` | 0 | TypeScript 通过 |
| `npm run build` | 0 | 1599 modules；JS 297.20 kB，gzip 92.21 kB |
| `cargo build --offline --locked -p jdeck --features custom-protocol` | 0 | 嵌入前端的原生 Windows 调试程序构建成功，约 15 MB；不将调试大小当作 release 体积指标 |
| `cargo run --offline --locked -p jdeck-core --example validate_m4 -- <隔离配置目录> doctor` | 0 | 实机只读检查 8 项，隔离配置未初始化时 62 分；java / javac 正确解析到本机 JDK 21，未写真实用户环境 |
| `cargo tree -p jdeck-shim --offline -e normal` | 0 | 运行依赖仅轻量 core、serde、serde_json、thiserror；未包含下载、哈希、GUI、注册表依赖 |
| `node --check scripts/prepare-shim.mjs` | 0 | JS 语法通过 |
| PowerShell Parser 检查 `verify-project.ps1` | 0 | 无语法错误 |
| PyYAML 解析 `desktop.yml` 并核对五组打包目标 | 0 | YAML 与矩阵结构通过；不等于远程 CI 已运行 |

调试期间一次桌面构建因之前启动的测试程序占用 `target/debug/jdeck.exe` 返回访问拒绝；已将该测试二进制在同目录改名为 `jdeck-smoke-running.exe`，随后最终桌面构建成功。没有更改系统权限。一次并行运行相同 Cargo example 也造成可执行文件占用，已改为顺序执行并在最终汇总中通过。

### 在线与安装器验收的实际阻塞

| 真实命令 | 退出码 | 实际输出 |
| --- | --- | --- |
| `cargo run --offline -p jdeck-core --example validate_m4 -- <output/m4-online/direct> install` | 1 | `curl: (6) Could not resolve host: api.foojay.io` |
| `cargo run --offline --locked -p jdeck-core --example validate_m4 -- <隔离下载配置> install http://127.0.0.1:7897` | 1 | `curl: (7) ... over proxy 127.0.0.1 ... Could not connect to server`；原始日志在 `output/verification/20261130-142258-617/online-install.log` |
| `npm run tauri -- build --debug --bundles nsis -- --offline --locked` | 1 | 应用与资源构建成功；首次下载官方 `nsis-3.13.zip` 时 DNS 失败，`os error 11001`；日志 `output/verification/m5-nsis-build.log` |
| 临时设置 HTTP_PROXY / HTTPS_PROXY / ALL_PROXY 为 `http://127.0.0.1:7897` 后运行 `npm run tauri -- bundle --debug --bundles nsis` | 1 | 官方 NSIS 工具链下载收到套接字权限拒绝，`os error 10013`；日志 `output/verification/m5-nsis-proxy.log` |

代理环境变量仅作用于对应验证进程，没有写系统环境变量或改镜像源。原有两个系统测试仍分别在创建隔离 HKCU 测试键、调用 FSCTL_SET_REPARSE_POINT 时返回 os error 5；没有改为 ignore、删除断言或模拟成功。

**验收结论：M1 已完成；M2–M5 主体代码与本地工程检查已有具体落地，但完整阶段门禁尚未全部通过。** 剩余必须真实完成的是：宿主机 HKCU / Junction 与桌面托盘联动、真实 Foojay 完整在线安装、Windows 安装器生成及安装测试、macOS / arm64 原生构建与 CI 产物。对应命令和清单已经写好，不将这些事项隐藏为“已完成”。

## 2026-12-01 M3–M5 继续实施

本轮修改、完整真实结果与剩余门禁见 [M3_M5_CONTINUATION_20261201.md](./M3_M5_CONTINUATION_20261201.md)。共 43 项 Rust 测试（41 通过、2 项原有系统权限失败），6 项 Node 测试通过；格式、编译、Clippy、前端构建、桌面二进制与打包 Shim 检查均通过。原生窗口已观察，界面访问授权超时；在线安装与官方 NSIS 工具链下载仍因 DNS 失败停止。没有标记 M3–M5 全阶段验收完成。


## 2026-12-01 启用按钮 current 权限修复

用户在旧测试实例点击启用时遇到 FSCTL_SET_REPARSE_POINT os error 5。已增加可选新 current 链接失败时的桌面 Shim 事务，保留 JAVA_HOME 同步与已有 current 的严格保护；在相同限制下真实验证 11→21→11。细节与最新 44/46 Rust 测试结果见 [CURRENT_LINK_PERMISSION_FIX_20261201.md](./CURRENT_LINK_PERMISSION_FIX_20261201.md)。最新二进制已构建并通过启动脚本 PrepareOnly 资源准备验证；旧窗口必须退出后使用 scripts/start-jdeck.ps1 重新启动。


## 2026-12-01 日常 CMD 接入修复

已定位机器 PATH 的硬编码 JDK 21 抢占，且用户与进程 PATH 都缺少 shims。新增终端状态与 Java CMD 入口、复制现有 CMD 接入命令、用户 CMD AutoRun 的可备份接入与恢复脚本。一个实际持续 CMD 内通过 11→21→11；hook 连续执行两次仅一个 shims 条目。永久 AutoRun 因当前权限无法代写，未标记已安装。具体操作与证据见 [CMD_INTEGRATION_20261201.md](./CMD_INTEGRATION_20261201.md)。


## 2026-12-01 M3–M5 执行核对与 Release 交付

已核对所有阶段均有落地。本轮原生界面完成窗口 11→21→11、Shim 验证、深色/system 保存、Doctor 与下载错误页验收；新增查询替换取消。Rust 48 项中 46 通过，2 项原有权限失败保留，6 项 Node 测试通过。优化 Release 构建成功，真实启动与正常退出码 0，便携 ZIP 和逐文件 SHA-256 检查通过。在线安装和 NSIS 仍受 DNS 阻塞，远程 CI 尚未配置。完整结果与交付位置见 [M3_M5_STATUS_20261201.md](./M3_M5_STATUS_20261201.md)。

## 2026-12-01 宿主机正式验收与 V1.0 发布闭环

本节为具备正常宿主机权限与网络后新增的真实验收，**不修改、不删除**上文任何受限于旧沙盒的历史记录。此前 46/48 是受限沙盒下的结果，本节在宿主机上达到 48/48，二者并存且均可追溯。环境：Windows x64，`rustc/cargo 1.100.1`、`node v26.13.1`、`npm 11.20.0`。逐条原始日志统一落在 `output/verification/20261201-final/`。

### M2 全量测试与原生 current Junction 验收（全部退出 0）

| 命令 | 退出码 | 真实结果 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 格式通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | 0 | **48/48 全部通过，0 failed，0 ignored**（core 4+32+9+3=48） |
| `node scripts/prepare-shim.mjs` | 0 | Prepared x86_64-pc-windows-msvc launcher: `src-tauri\binaries\jdeck-shim` |
| `cargo run --offline --locked -p jdeck-core --example shim_hot_switch -- src-tauri/binaries/jdeck-shim "C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot" "D:\software_env\jdk21" --with-current` | 0 | 11.0.16.1 → 21 → 11.0.16.1；`current` Junction 每次切换后 canonicalize 均与目标 JDK 一致；父进程 JAVA_HOME 未变、PATH 未变、无持久化环境写入 |

此前受沙盒权限拒绝的两项测试在宿主机全部通过：`shims::tests::current_link_can_commit_rollback_and_reject_real_directories`（ok）、`environment::backend::tests::registry_roundtrip_in_isolated_user_test_key`（ok）。未改断言、未加 `#[ignore]`、未放宽任何测试；无需修复源码。热切换日志中记录的 JVM 启动耗时为 273.84/437.43/98.70 ms（含 JVM 启动），不作为纯 Shim 开销的 <1ms 承诺。

### M4 真实 Foojay Disco API v3 在线安装（退出 0）

- 连通性：直连 `https://api.foojay.io/disco/v3.0/packages?jdk_version=21&distribution=temurin&...` 返回 HTTP 200、1732 字节、1.79 s；`http://127.0.0.1:7897` 代理虽返回 200 但 15 s 仅收到 10 MB，故按纪律优先使用直连。
- **一次执行事故已如实记录并清理**：首次脚本误把 PowerShell 只读自动变量 `$home` 当作可写变量，隔离目录实际落到 `C:\Users\Administrator`。该次下载在约 80/191 MB 处报 `curl: (56) schannel: server closed abruptly (missing close_notify)`。已按创建时间精确删除由此生成的 `C:\Users\Administrator\config.json`、`config.lock`、空 `jdks` 及 `.jdeck-staging`；真实用户 `PATH`/`JAVA_HOME`（`D:\software_env\jdk21`）与各系统日志目录均未改动。清理后改用绝对隔离目录，schannel (56) 不再复现，判定为运行环境/连接偶发问题而非源码缺陷。
- 官方验收命令（隔离目录必须用绝对路径）：`cargo run --offline --locked -p jdeck-core --example validate_m4 -- E:\thesis-code\gemini_env\other_action_solution\JDeck\output\m4-online\run install` → 退出 0。相对路径 `output/m4-online/run` 会被 example 拒绝（`An absolute isolated profile is required`，退出 1），这是用例自带的隔离约束，不是失败。
- 完整链路实测通过：Foojay `/packages` 查询 → `/ids/{id}` 元数据与 SHA-256 → 流式下载 191,150,540 字节 → SHA-256 校验 → 系统 `bsdtar` 安全解压 → 自动登记 → Shim 实际执行 `java -version` 输出 `openjdk version "17.0.21.1" 2026-11-17 / Temurin-17.0.21.1+2`。
- 安装产物：`output/m4-online/run/jdks/jdeck-f2202edbd953fe395522987b671355e9/jdk-17.0.21.1+2`，`config.json` revision=2 已登记该 JDK（x86_64、source=managed）；日志 `output/verification/20261201-final/m4-online-official.log`（105,810 字节）。下载进度中的 `speed` 起伏为“累计字节/累计耗时”的平均值现象，非速度计算错误。
- 现有 4 项单测已覆盖此前未实测的环节：Foojay v3 双字段解析、可选元数据/未知 size、SHA-256 与路径守卫、真实 ZIP/tar.gz 安装与恶意 tar 预拒绝；随 48/48 全绿通过。本轮无源码改动。

### M5 前端与 Windows 安装包（NSIS & MSI）

| 命令 | 退出码 | 真实结果 |
| --- | --- | --- |
| `npm run test` | 0 | 6/6 Node 测试通过（launcher 架构、进度竞态、重试与历史隔离、陈旧事件） |
| `npm run build` | 0 | 1601 modules；`dist/assets/index-DZ3RE2gX.js` 299.92 kB（gzip 93.23 kB）、CSS 20.46 kB，7.46 s |
| `node scripts/prepare-shim.mjs` | 0 | Shim 406,528 字节 |
| `npm run tauri -- build --bundles nsis,msi -- --offline --locked` | 0 | release 构建 3m12s；首次联网下载 NSIS 3.13 与 WiX 3.14 工具链并通过 hash 校验 |
| `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc`（首次） | 1 | 脚本默认按交叉编译布局 `target/<triple>/release/` 找 Shim；本次为 host 构建，实际在 `target/release/` |
| `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host` | 0 | 校验随带 Shim 与 prepared 资源一致（406,528 字节）、2 个安装包齐全并生成 SHA-256 清单 |

`--host` 是 `verify-bundle.mjs` 自带的 host 构建布局参数，非放宽校验。安装包产物与摘要：

| 产物 | 路径 | 大小 | SHA-256 |
| --- | --- | --- | --- |
| NSIS | `target/release/bundle/nsis/JDeck_0.1.0_x64-setup.exe` | 1,830,054 字节（1.75 MiB） | `c71cbb979f7ac5af46c5de10c9128726d46705ded85af48f63903aa0e024d1e1` |
| MSI | `target/release/bundle/msi/JDeck_0.1.0_x64_en-US.msi` | 2,830,336 字节（2.70 MiB） | `f13cee1bc1c22350d82ddee6dfa0f18122698b20b3dedc07b6c5ca7d9a3316b0` |

摘要清单：`target/release/bundle/SHA256SUMS-x86_64-pc-windows-msvc.txt`。打包配置、图标、资源路径均无错误，无需修复。

### 任务4 收尾核对

- `.gitignore` 已覆盖 `/node_modules/`、`/dist/`、`/target/`、`/src-tauri/gen/`、`/src-tauri/binaries/`、`/output/`、`*.log`、`.DS_Store`；所有验收日志与安装包产物均落在被忽略目录，不会进入版本库。当前工作目录非 Git 仓库，本轮未做提交/推送。
- 未修改任何真实用户 `PATH`、`JAVA_HOME` 或系统注册表；所有写入均在隔离目录或隔离 HKCU 测试键中完成。

### 阶段状态更新（截至本节）

| 阶段 | 状态 | 依据 |
| --- | --- | --- |
| M1 | 已完成 | 历史记录，本轮未重复 |
| M2 | **已完成（宿主机门禁通过）** | 48/48 全绿 + current Junction 真机 11→21→11 |
| M3 | 主体完成（历史） | 窗口/CMD/Doctor 实机记录见历史章节；本轮未重复点测 |
| M4 | **已完成（真实在线安装通过）** | Foojay 直连端到端 + SHA-256 + bsdtar + java -version 退出 0 |
| M5 | **Windows x64 NSIS/MSI 已完成** | 两个安装包构建与 SHA-256 校验通过 |

**仍如实标注为未完成、不提前标记的事项**：macOS（arm64/Intel/universal）与 Windows arm64 的原生构建未在对应 runner 上实机执行；远程 GitHub Actions `desktop.yml` 未推送触发、CI 产物未核验；系统托盘 ↔ 主窗口双向切换、关闭到托盘、开机自启等需要人工点击确认的项尚未完成（见下文人工清单）。签名 / notarization 未配置。

---

## 2026-12-01 普通 CMD 切换 JDK 根因修复（CMD AutoRun 原生接入）

本节新增，不改动上文任何历史记录。根因分析见 `plan/CMD_SWITCH_ROOT_CAUSE_AND_FIX.md`：本机 `HKLM\...\Environment\Path` 硬编码 `D:\software_env\jdk21\bin`（重复两次）与 `...\jre\bin`，Machine PATH 永远排在 User PATH 之前，因此新开的普通 CMD 无论用户 PATH 如何前置都会命中旧 JDK 21。修复方向为**免管理员的用户级 CMD AutoRun 接入**，不写 HKLM、不改用户 PATH、不改真实 JAVA_HOME。

### 实现（jdeck-core 原生，winreg 已缓存，无新 crate）

- 新增 `crates/jdeck-core/src/terminal/cmd_autorun.rs`：
  - 状态检测 `CmdStatus { machine_path_conflicts, user_path_has_shims, cmd_autorun_installed, cmd_autorun_other_profile }`；`detect(store)` 与 Doctor 专用 `detect_global_for_doctor()` 精准列出 HKLM PATH 中的 JDK/JRE `bin`、`jre\bin`、`Oracle\Java\javapath` 抢占项（引号感知按分号切分、去重、排除 system32 等噪声）。
  - 托管脚本 `jdeck-cmd-init.cmd` 写入 `store.home()`，用 `%~dp0` 运行时定位 shims，绝不写死测试路径；含 `@if /I "%PATH:~0,N%"=="%~dp0shims;" exit /b 0` 幂等守卫，重复执行不重复前置 PATH。
  - 安装 `install(store, shim_source, replace_other)`：进程内锁 → 部署 shims → 写脚本 → 备份原 `AutoRun` 原值与注册表类型（`REG_SZ`/`REG_EXPAND_SZ`）到 `<JDECK_HOME>/backups/` 并写 `cmd-integration-receipt.json`（schema_version=1，含 profile/before/after）→ 原值非空时以 `& if exist "..." call "..."` 追加，绝不覆盖用户命令 → 二次确认后写入并回读校验；指向其他 profile 时默认报错、`replace_other=true` 可安全改指向。
  - 卸载 `remove(store)`：strict `compare-before-restore`——无 receipt 报错、当前值 == before 幂等、当前值 != after（外部改动）拒绝覆盖。
  - 非法 home（含 `"`/`%`/`!`/CR/LF/NUL）在任何写入前拒绝。
- `crates/jdeck-core/src/terminal.rs`：`TerminalStatus` 增加 `cmd` 字段，status() 填充检测结果。
- `crates/jdeck-core/src/doctor.rs`：新增 `machine-path` 体检项，列 HKLM 冲突目录并分两版指引（未接入→引导「一键接入」；已接入→说明 PowerShell/Git Bash/IDE 仍需管理员清理）；保留 `machine_path_conflicts()` API。Doctor.tsx 通用渲染 checks，无需硬改前端即可展示。
- IPC：`src-tauri/src/commands/mod.rs` 新增 `install_cmd_autorun` / `remove_cmd_autorun`，`src-tauri/src/lib.rs` 注册；前端 `src/lib/types.ts`、`src/lib/ipc.ts`、`src/components/TerminalConnection.tsx` 升级：冲突高亮列具体路径 + 「一键接入所有普通 CMD（免管理员）」主按钮、已接入绿色就绪 + 「卸载」、旧目录「更新为当前 JDeck 目录」。
- 参考实现 `scripts/setup-cmd-integration.ps1` 的 AutoRun 语义移植到 Rust；**未引入任何新 crate**。

### 测试与质量门禁（全部退出 0）

| 命令 | 退出码 | 真实结果 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 格式通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | 0 | **59/59 全通过**（4+43+9+3），0 failed 0 ignored；新增 12 项 CMD 测试全绿 |
| `npm run typecheck` | 0 | tsc --noEmit 通过 |
| `npm run test` | 0 | 6/6 Node 测试通过 |
| `npm run build` | 0 | 1601 modules；`dist/assets/index-YPSGFfX6.js` 302.73 kB（gzip 93.90 kB） |

新增 12 项测试：4 项纯函数（HKLM 抢占检测/幂等脚本/非法路径拒绝/追加与改指向保留用户命令）+ 8 项 Windows 隔离注册表键集成（`machine_path_conflicts_are_listed_for_the_real_system`、`fresh_install_appends_hook_and_writes_backup`、`existing_autorun_is_appended_and_its_kind_preserved`、`repeated_install_is_idempotent`、`other_profile_is_detected_and_can_be_retargeted`、`remove_restores_exact_previous_value_and_refuses_external_edits`、`illegal_home_is_rejected_before_any_write` 等）。全部写入落在隔离临时目录与 `HKCU\Software\JDeckTests\cmd-{pid}-{nanos}-{tag}`，Drop 时清理；**未触碰真实 HKLM / 用户 PATH / JAVA_HOME**；未改断言、未加 `#[ignore]`。

### 真实 CMD 语义验证（隔离，退出 0）

用 `cmd /d /c` 在隔离临时目录执行托管脚本语义（初始 PATH 设为 `C:\fake\jdk21\bin;C:\Windows\system32`，模拟 HKLM 抢占）：两次调用后 PATH 均为 `<tmp>\shims;C:\fake\jdk21\bin;C:\Windows\system32`，第二次未重复前置 → 幂等守卫在真 CMD 下成立；临时目录已删除。

### 打包与启动

- 修复 `scripts/package-portable.ps1` 两处真实问题：①PowerShell 5.1 在 `$ErrorActionPreference='Stop'` 下把 node/npm/cargo 的正常 stderr 进度当终止错误（脚本已逐步用 `$LASTEXITCODE` 检查，改为 5.1 用 Continue、7+ 保持 Stop）；②`node -e` 内嵌 JS 的双引号在 Windows PowerShell 5.1 命令行传递中被吞，导致架构校验 `import ... from ./scripts/...` 语法错误，改用单引号 import。两处均为脚本兼容性修复，不放宽任何校验。
- `node scripts/prepare-shim.mjs` 退出 0；`.\scripts\package-portable.ps1 -Build` 退出 0。
- 便携产物（最终版，含 TerminalConnection 按钮去重修复）：`output/portable/JDeck_0.1.0_x86_64-pc-windows-msvc_portable_dc09da4566ed.zip`，SHA-256 `f6cca9fb799098669b75044a2f30a4764e1400d4e18bc98a788d665926fa872a`。（中间版 `..._8030fa36101d.zip` SHA-256 `4129517837846e64322542f3714ddec15adf0c57fb1644b2d70f916e8a49fd78` 为按钮修复前产物，保留可追溯。）
- 收尾修正：`TerminalConnection.tsx` 移除与「冲突接入 / 旧目录更新」按钮重复且会用 `replaceOther=false` 报错的底部「手动接入」按钮，仅在无冲突/未接入/无旧目录时显示；修正后 `npm run build` 再次退出 0（`dist/assets/index-Bse1eUft.js` 302.76 kB / gzip 93.91 kB），并重新打包、重跑 `cargo build --offline --locked -p jdeck --features custom-protocol` 退出 0。
- 停止旧进程后用 `.\scripts\start-jdeck.ps1` 启动最新 debug 构建（新哈希 `b0fb668a28cc`），PID 34580、窗口标题 JDeck，交人工验收。

### 状态

CMD 普通窗口切换根因修复的**代码、门禁、隔离测试、CMD 语义验证、打包均已通过**；「真机点击一键接入后新开普通 CMD 验证 where java / 21↔11 实时热切换、卸载精确恢复」属于需要人工点击确认的项，交由用户按下方步骤实测，未提前标记为已完成。

## 2026-12-01 隔离环境真机 CMD 端到端闭环验证（用户「继续」后追加）

本节新增，不改动上文任何历史记录。目的：在**完全隔离**的环境里用真实组件跑通「一键接入 → 选中 JDK → 新开普通 CMD → 同会话 21↔11 热切换 → 卸载回落」全链路，补齐上一节仅做脚本语义验证、未用真实 shim + 真实 JDK 的缺口。所有读写均落在隔离目录与 `cmd.exe` 进程级 PATH，**未触碰真实 HKLM / 用户 PATH / JAVA_HOME / AutoRun**。

### 隔离夹具

- 目录：`output/verification/cmd-e2e/{home,work}`；`home/shims/java.exe` 与 `javac.exe` 直接复制自 `src-tauri/binaries/jdeck-shim`（406,528 字节，即真实发布 shim）。
- `home/config.json`（schema_version=1，1,499 字节）：登记真实 Microsoft JDK 11（`C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot`，11.0.16.1）与 Oracle JDK 21（`D:\software_env\jdk21`，21），`global_jdk_id=jdk11`，祖先链无 `.java-version` 干扰。
- `home/jdeck-cmd-init.cmd`（165 字节）：精确复现 `hook_contents`，prefix=93（`<isolatedHome>\shims` 的 UTF-16 长度 + 1），4 行含幂等守卫与 `@set "PATH=%~dp0shims;%PATH%"`。
- `work/test.cmd`：把 PATH 设成被抢占的 `D:\software_env\jdk21\bin;C:\Windows\system32;C:\Windows`（模拟 HKLM 抢占）→ `call` hook → 三步切换；切换用绝对路径 `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe` 调用 `setjdk.ps1` 改 `global_jdk_id`（首轮因 PATH 不含 PowerShell 导致切换脚本未执行，已修正为绝对路径）。
- 用 `Start-Process -RedirectStandardOutput/-RedirectStandardError` 捕获 `cmd.exe /d /c` 输出，规避 PowerShell 5.1 把 `java -version` 的 stderr 误判为 NativeCommandError。

### 真实验证结果（两次 `cmd.exe` 均 exit=0）

| 步骤 | `where java` 首项 | `java -version` | 结论 |
| --- | --- | --- | --- |
| STEP1 接入后选中 11 | `<isolatedHome>\shims\java.exe`（jdk21\bin 退居第二） | `openjdk version "11.0.16.1"` | shims 成功抢占被 HKLM 硬编码的 jdk21 |
| STEP2 同会话切 21（不新开窗口） | — | `openjdk version "21" 2023-09-19` | 实时热切换生效 |
| STEP3 同会话切回 11（不新开窗口） | — | `openjdk version "11.0.16.1"` | 双向热切换均生效 |
| 幂等：二次 `call` hook 后 PATH | `<isolatedHome>\shims;D:\software_env\jdk21\bin;C:\Windows\system32;C:\Windows` | — | shims 仅前置一次，无重复 |
| 卸载对照：不 call hook | `D:\software_env\jdk21\bin\java.exe` | `openjdk version "21"` | 卸载后精确回落到被抢占的旧 21 |

验证结束时 `config.json` 的 `global_jdk_id` 复位为 `jdk11`，隔离目录保留在 `output/verification/cmd-e2e/` 供追溯（属 `.gitignore` 的 `/output/`，不会入库）。

### 状态

至此，普通 CMD 切换 JDK 问题在**隔离真机环境（真实 shim + 真实 JDK 11/21 + 真实 cmd.exe）已端到端闭环通过**：接入抢占、11→21→11 同会话热切换、幂等守卫、卸载回落四项全部符合预期。仍需用户在**真实 GUI** 点击「一键接入」并开真实系统 CMD 做最终确认（该步涉及写真实 `HKCU` AutoRun，按纪律留给用户点击触发），未提前标记为已完成。

## 2026-12-02 真实 GUI 点击暴露的 `os error 5` 修复（winreg 只读句柄）

本节新增，不改动上文任何历史记录。用户在真实 GUI 点击「一键接入所有普通 CMD」时报 `I/O error: 拒绝访问。(os error 5)`；隔离测试此前全绿，属真实环境差异，按 systematic-debugging 先取证后修复。

### 根因（证据链）

- 点击后 `<JDECK_HOME>/backups/`、`cmd-integration-receipt.json`、`jdeck-cmd-init.cmd` 均已生成（10:03:34），receipt 的 `after` 已算好并含 JDeck hook；
- 但 `HKCU\Software\Microsoft\Command Processor\AutoRun` 当前值仍是 before（Anaconda 的 `conda_hook.bat`），说明失败点在 `cmd_autorun.rs:519` 的 `write_value → set_raw_value`；
- winreg 0.55 的 `RegKey::open_subkey()` **只给 `KEY_READ` 只读句柄**（其 CHANGELOG 明示）。`open_key()` 对**已存在的键**走只读分支；真实机器该键因 Anaconda hook 已存在，写入即 `ERROR_ACCESS_DENIED (os error 5)`。卸载路径同理失败。
- 隔离测试之所以漏掉：测试用 `create_subkey`（`KEY_ALL_ACCESS` 句柄）直接注入 `install_in_key`，从未走 `open_key()` 对已存在键重开这条真实路径。

### 修复（`crates/jdeck-core/src/terminal/cmd_autorun.rs`）

- `open_key()` 改用 `open_subkey_with_flags(path, KEY_READ | KEY_SET_VALUE)` 打开已存在键，确保 AutoRun 可写；新建分支保持 `create_subkey`。
- `detect()` 增加 Command Processor 键不存在（`NotFound`）的容错——全新 Windows 配置应判定「未接入」而非让状态查询失败。
- 新增回归测试 `install_and_remove_work_on_a_preexisting_key_reopened_for_update`：预置一条 `(REG_EXPAND_SZ)` 原 AutoRun，用 `open_key()`（=`reopen()`，真实 GUI 路径）重开键后安装 + 卸载，验证保留原值与类型；此测试在修复前会因只读句柄报 os error 5 失败，修复后通过。

### 验证（全部退出 0）

| 命令 | 退出码 | 结果 |
| --- | --- | --- |
| `cargo fmt --all -- --check` | 0 | 格式通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 0 | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | 0 | **60/60 全通过**（44+9+4+3），新增 1 项回归测试，0 failed 0 ignored |
| `cargo build --offline --locked -p jdeck --features custom-protocol` | 0 | debug 修复版就绪 |

### 残留清理（未触碰用户真实配置）

失败点击留下孤立的 receipt / hook / lock / backup。清理前只读核对：当前 AutoRun 与 receipt.before 文本**完全一致**，证明注册表写入从未发生（否则中止不删）。据此仅删除这 4 类半成品：`cmd-integration-receipt.json`、`jdeck-cmd-init.cmd`、`cmd-integration.lock`、`backups/cmd-autorun-*.json`；`config.json`、`shims/`、`current` 及真实 PATH/JAVA_HOME/AutoRun 均未改动。

### 状态

修复版 debug 已重启（PID 41748，构建哈希 `05542a12b980`），待用户再次点击「一键接入」确认。

### 发布产物重打包（含此修复，全部退出 0）

后台执行 `node scripts/prepare-shim.mjs` + `.\scripts\package-portable.ps1 -Build` + `npm run tauri -- build --bundles nsis,msi -- --offline --locked`，三步 EXIT 均为 0（日志 `output/verification/repack-autorun-fix.log`）。`node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host` 退出 0：shim 406,528 字节、2 个安装包校验通过，清单 `target/release/bundle/SHA256SUMS-x86_64-pc-windows-msvc.txt`。

| 产物 | 大小（字节） | SHA-256 |
| --- | --- | --- |
| `output/portable/JDeck_0.1.0_x86_64-pc-windows-msvc_portable_84852d12600f.zip` | 2,488,460 | `0eff114c3dad9e3b2f126ea9baae22305ef33315ff30fdea0edd26a5a38dd109` |
| `target/release/bundle/nsis/JDeck_0.1.0_x64-setup.exe` | 1,850,186 | `4183b34c511a9e946171969edab6fde681c4ad36c713e0551596229d972cc0ca` |
| `target/release/bundle/msi/JDeck_0.1.0_x64_en-US.msi` | 2,859,008 | `17bf0b1bfc466a464a5550f06da6b112b900190cf8533480e03eecf567d967cb` |

发布产物现已全部包含 winreg 只读句柄修复；修复前的便携包 `..._dc09da4566ed.zip` 保留可追溯但不再作为交付版。真机 GUI 点击确认仍留用户实测。

## 2026-12-09 · v0.2.0 M6 项目级环境绑定

- 新增 `crates/jdeck-core/src/projects.rs`：识别 Maven / Gradle 构建声明及 `.java-version` / `.jdeck.json`，归一化 `1.8`，解析 Maven 属性引用和 Gradle toolchain / compatibility；`list_projects` 返回目录、绑定 JDK 与 matched / mismatch / missing_jdk 状态。
- 绑定默认只更新 `config.json`，路径规范化且幂等去重；可选写入 JDK 主版本 `.java-version`。已有不同版本文件或 `.jdeck.json` 时保留并报错；解绑清理前比较内容，删除前备份到隔离 home 的 `backups/`。
- 注册 Projects IPC 与目录打开命令；新增 `src/pages/Projects.tsx`、左侧导航、推荐版本一键对齐和缺失主版本跳转下载中心预选。前端具备 loading / empty / error / retry 状态与防重复操作。
- 新增真实 `jdeck-shim` 集成测试：目录 A 选择 JDK 11、目录 B 选择 JDK 21、未绑定目录回落全局 JDK 8，均通过原生探针验证 `JAVA_HOME`。

### M6 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **67/67 通过**（4 + 50 + 9 + 3 + 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过 |
| `npm run typecheck` / `npm run build` | 均通过；Vite 1602 modules transformed |

测试仅使用临时目录和隔离注册表键，未写真实 PowerShell Profile、Maven settings 或系统 HKLM。

## 2026-12-09 · v0.2.0 M7 PowerShell 与单实例唤起

- 新增 `crates/jdeck-core/src/terminal/powershell_profile.rs`：同时管理 Windows PowerShell 5.1 与 PowerShell 7+ 用户 Profile，以标记块幂等前置当前 `<JDECK_HOME>/shims`；保留 UTF-8 BOM 与块外内容，支持旧目录检测和显式重定向。
- 安装前写入 `backups/ps-profile-*.json` 并维护 `ps-integration-receipt.json`；Profile 采用同目录临时文件原子替换。卸载按 before / after / 当前内容比较，未变时精确恢复，存在块外后续编辑时仅剥除 JDeck 块，损坏或意外变化则停止覆盖；重复安装和卸载均幂等。
- `TerminalStatus` 增加 PowerShell 状态，注册安装/卸载 IPC，终端接入 UI 并列展示 CMD 与 PowerShell 5.1 / 7+ 的每份 Profile 状态和操作；`doctor.rs` 的 Machine PATH 提示同步指向两类终端接入。
- Windows 单实例冲突时通过已缓存 `windows-sys` 查找标题为 JDeck 的既有窗口，排除第二进程自身 PID，恢复并置前后隐藏新窗口、以退出码 0 退出。
- 真实 `powershell.exe -NoProfile` 隔离测试：人为设置 decoy PATH 后 dot-source 临时 Profile，验证 `Get-Command java` 命中隔离 shims，三次加载 PATH 不重复 prepend；测试结束只清理临时 Profile，未读取或修改真实用户 Profile。

### M7 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **72/72 通过**（4 + 55 + 9 + 3 + 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过 |
| `npm run typecheck` / `npm run build` | 均通过；Vite 1602 modules transformed |

## 2026-12-09 · v0.2.0 M8 Maven、CLI 与发布实现

- 新增 `crates/jdeck-core/src/maven.rs`：探测 mvn、settings.xml、镜像与 localRepository，统计仓库体积；官方 / 阿里云 / 腾讯云 / 华为云切换采用标记块与精准文本替换，保留 servers / profiles / proxies、未知 mirror、注释和 CDATA。修改幂等，恢复执行 compare-before-restore，原缺失文件也可安全恢复。
- 新增 Maven IPC 与 `src/pages/Maven.tsx`，提供镜像、仓库路径、体积、mvn 状态、备份列表和确认恢复；异常与后续修改冲突均有可见反馈。
- 新增零外部参数解析依赖的 `crates/jdeck-cli`，实现 `--version` / `--help` / `ls` / `list` / `current` / `use` / `local [--file]` / `projects` / `doctor`；通过 core 与 GUI 共享配置和锁。6 个真实二进制集成测试覆盖所有命令与错误退出。
- Shim 部署自动识别相邻 `jdeck-cli(.exe)`，以同一 staging 原子事务安装为 `jdeck(.exe)`；manifest 增 serde default 的 CLI 标记，未知文件防护保留。prepare、Tauri resources、便携包与 verify-bundle 均覆盖 CLI。
- 根 Cargo.toml、Cargo.lock、package.json、package-lock.json、tauri.conf.json 与 App 版本统一为 `0.2.0`；README 更新 M6–M8 能力和使用边界。

### M8 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **86/86 通过**（src-tauri 4 + CLI 6 + core lib 63 + core integration 9 + shim forwarding 3 + project binding 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过 |
| `npm run typecheck` / `npm run build` | 均通过；Vite 1603 modules transformed |
| `npm test` | **6/6 通过** |

### 发布前独立审查与修复复核

- 审查发现并已修复：生产 Tauri 无扩展名 `jdeck-cli` 资源的部署探测、解绑配置提交失败时恢复已删除版本文件、PowerShell 多 Profile 或 receipt 写入失败时逆序原子回滚。
- 阿里云预设按 V0_2_PLAN 统一为 `https://maven.aliyun.com/repository/public`（仍识别旧 central 配置）；CLI `ls/list` 同时标记当前目录 effective 与 global；Maven 页面改用主题 token 并保留尚未保存的仓库输入。
- 同步修复 Windows `Shims` 大小写识别和 Maven/Gradle 混合项目的来源优先级；新增生产资源布局、事务故障注入与 effective 覆盖回归测试，并完成 Maven 主题与输入状态静态复核。
- 一次复核门禁在 Rust 96/96 全绿后误调用不存在的 `scripts/test.mjs` 而退出 1；改用项目实际 `npm test` 并从头重跑，后台 `pwsh-965d3f49f6a149e2` 全链退出 0。

| 最终复核命令 | 结果 |
| --- | --- |
| fmt / workspace clippy `-D warnings` | 通过、零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **96/96 通过**（src-tauri 4 + CLI 8 + core lib 71 + core integration 9 + shim forwarding 3 + project binding 1），0 failed，0 ignored |
| core no-default-features check | 通过 |
| `npm test` / typecheck / build | **6/6**；typecheck/build 通过，Vite 1603 modules |

首次生成的 v0.2.0 发布包早于上述审查修复，全部重新打包后才可作为交付版。

### v0.2.0 最终发布验收

- 独立 reviewer 二次只读复核：原 2 Critical、4 Important、3 Minor 全部关闭，无新增 Critical / Important。生产无扩展 CLI 资源布局、解绑失败回滚和 PowerShell 多 Profile / receipt 回滚均有针对性测试。
- 后台 `pwsh-7e47cb1ad4354aa0` 完成最终重建：portable `-Build`、NSIS、MSI 全链退出 0。最终显式执行 `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host` 退出 0；prepared 与 packaged Shim / CLI 字节一致（406,016 / 766,464 字节）。
- 最终 release CLI 在隔离 JDECK_HOME / USERPROFILE / 项目目录中依次运行 `--version`、`--help`、`ls`、`list`、`current`、`use smoke-jdk`、`local smoke-jdk`、`local 21 --file`、`projects`、`doctor`，全部退出 0。`doctor` 保持只读；未写真实 Profile、Maven settings 或 HKLM。
- 最终便携 GUI 在独立输出目录的隔离 home 下启动；首实例持续运行，第二实例退出 0，隔离 config.json 创建成功。验证结束仅终止已知测试 PID。ZIP 内容核对为 `JDeck.exe`、`jdeck-shim`、`jdeck-cli`、`Start-JDeck.cmd`、manifest、LICENSE 与 README。

| 最终交付产物 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `output/portable/JDeck_0.2.0_x86_64-pc-windows-msvc_portable_e12135eac4cd.zip` | 2,995,734 | `e6ff6b41eb826ea46cdc61fc4ef754e9af992237b81d9337b09070d468c0037f` |
| `target/release/bundle/nsis/JDeck_0.2.0_x64-setup.exe` | 2,043,670 | `4bbeb5270369ec5985d089b0097f77ac9989be9c8260d3e0eecd156470f0c88e` |
| `target/release/bundle/msi/JDeck_0.2.0_x64_en-US.msi` | 3,358,720 | `cca1f5d154a4a20e6845cc17ec6a98a727972aa5a301ba4bb299fa808bcba60c` |

说明：verify-bundle 的通用 SHA256SUMS 文件仍按既有设计列出 bundle 目录内全部 4 个 exe/msi（含历史 v0.1.0）；本表与 `output/v0.2.0-windows-SHA256SUMS.txt` 仅锁定本次 v0.2.0 三个交付产物。


## 2026-12-10 · v0.3.0 M9 中英双语国际化（i18n）

本节新增，不改动上文任何历史记录。标题中的「M9」指 `V0_3_PLAN.md` 的里程碑编号，与上文 v0.1.0 的 M9 无关。

### 配置模型

- `crates/jdeck-core/src/model.rs` 新增 `Language { System | ZhCn("zh-CN") | EnUs("en-US") }` 与 `ResolvedLanguage`；`Config.language` 带 `#[serde(default)]`，`schema_version` 仍为 `1`，`v0.1.0` / `v0.2.0` 的 `config.json` 缺少该字段时自动反序列化为 `System`。
- `management::Settings` 增加同样带 `#[serde(default)]` 的 `language`，并在保存与失败回滚路径中一并纳入，避免部分字段回滚不一致。
- 新增 `platform::detect_system_locale()`：Windows 读取 `HKCU\Control Panel\International\LocaleName`（只读），其他平台读取 `LC_ALL` / `LC_MESSAGES` / `LANG`；无法判定时按文档约定回落 `zh-CN`（保持既有行为）。

### 前端零依赖强类型 i18n

- `src/i18n/zh-CN.ts`（中文词典，`as const` 生成 `MessageKey`）、`src/i18n/en-US.ts`（`as const satisfies Messages`，缺失/多余 Key 直接编译失败）、`src/i18n/index.ts`（`resolveLocale` / `formatMessage` / `translate` / `t` / `useI18n`）。
- `useI18n()` 用 `useSyncExternalStore` 订阅模块级语言，不引入任何第三方 i18n 包；`setLanguage()` 由 `App.tsx` 在 `config.language` 变化时调用，同时同步 `<html lang>`。
- 已全量替换硬编码中文：`App.tsx`、`Installed`、`Download`、`Projects`、`Maven`、`Doctor`、`Settings`、`TerminalConnection`、`lib/ipc.ts` 的「请打开 JDeck 桌面应用」提示。
- `Settings` 的「外观与语言」区新增界面语言选择器（跟随系统 / 简体中文 / English），保存后全局界面与托盘即时生效。

### 原生托盘双语

- `src-tauri/src/tray.rs`：状态行（`尚未选择 Java 环境` / `No JDK selected`）、`打开 JDeck` / `Open JDeck`、`设置` / `Settings`、`退出` / `Quit`、Tooltip（`JDeck · Java 环境控制台` / `JDeck · Java Environment Control Deck`）全部由 `config.language` 经同一 `text()` 映射生成；`apply_config` → `tray::refresh` 同时刷新菜单与 Tooltip。

### M9 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **101/101 通过**（src-tauri 6 + CLI 8 + core lib 74 + core integration 9 + shim forwarding 3 + project binding 1），0 failed，0 ignored；原 96 项未改动、未放宽 |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过 |
| `npm run typecheck` | 通过 |
| `npm test` | **14/14 通过**（原 6 项 + 新增 `tests/i18n.test.mjs` 8 项） |
| `npm run build` | 1606 modules；JS 362.15 kB（gzip 107.95 kB） |

新增 Rust 测试 5 项：老配置无 `language` 字段默认兼容、三种语言序列化/反序列化回环、`System` 区域解析与回落、托盘中英双语显式映射、`System` 必定收敛到两种 locale 之一。新增 Node 测试 8 项：Key 集合双向一致、无空值/无填充空白/占位符括号平衡、占位符跨语言一一对应、英文词典无残留中文（语言选择器自身名称除外）、`resolveLocale` 边界、`isLanguage` 非法值、`translate` 占位符替换与未知占位符保留、全量 Key 双语言非空。

已知范围说明：`doctor.rs` 返回的体检标题与详情属 Rust 侧运行时文案，M9 未纳入翻译（`V0_3_PLAN.md` 的范围为前端硬编码中文与原生托盘）；该部分在英文界面下仍显示中文，后续里程碑可按需扩展。

## 2026-12-10 · v0.3.0 M10 Gradle 镜像管家 + 应用内更新检查

### Gradle 镜像源与缓存管家（`crates/jdeck-core/src/gradle.rs`）

- 探测：`GRADLE_USER_HOME`（仅接受绝对路径）优先，否则 `~/.gradle`；返回 `GradleHomeSource`；`init.d/jdeck-mirrors.gradle` 的存在性、归属与预设识别；`caches` 目录体积（在 `spawn_blocking` 中计算，不阻塞 UI）；`gradle` 可执行文件与版本（缺失时友好提示，不报错）；`<JDECK_HOME>/backups/gradle-init-*` 备份清单。
- 预设：官方源（清理托管脚本）、阿里云（public / google / gradle-plugin 三个仓库）、腾讯云、华为云；生成的脚本头部固定写入 `// Managed by JDeck - Gradle mirrors` 与 `// preset: <slug>`，脚本通过 Gradle 官方 `init.d` 机制映射 `mavenCentral()` / `google()` / `gradlePluginPortal()`，**不修改任何项目 `build.gradle`**。
- 安全：写入前先备份到 `<JDECK_HOME>/backups/`（原脚本 + after 快照 + JSON receipt），同目录临时文件 `sync_all` 后原子替换；脚本被手工修改（托管标记存在但内容与任何预设都不一致）→ 拒绝覆盖；同名非 JDeck 脚本 → 拒绝覆盖；恢复执行 `compare-before-restore`，后续编辑存在时停止并保留当前文件。
- 幂等：内容未变化时不写盘、不产生新备份；`preset: official` 在无托管脚本时为空操作。
- IPC：`gradle_status` / `apply_gradle_mirror` / `restore_gradle_backup`；前端 `src/pages/Gradle.tsx` + `src/pages/BuildTools.tsx` 双 Tab（Maven / Gradle），侧边栏仍为 6 项，中英双语完整覆盖。

### 应用内更新检查（`crates/jdeck-core/src/updater.rs`）

- 复用 `transport::CurlClient`（系统 `curl`，强制 HTTPS、`--proto =https`、遵循 `config.proxy`、`--max-time`、取消标志），请求 `https://api.github.com/repos/<owner>/<repo>/releases/latest`；仓库地址由常量 `DEFAULT_REPOSITORY` 提供，可用 `JDECK_RELEASE_REPOSITORY` 覆盖，并在拼接前校验 `owner/name` 形状。
- 版本比较使用已缓存 `semver 1.0.28`：`parse_version` 去除可选 `v` 前缀并拒绝非法 tag；`compare_versions` 忽略 build metadata（符合 semver 规范），预发布版按 semver 规则排序。
- 资产匹配按 OS/架构：Windows x64 `.exe` → `.msi` → `.zip`，Windows arm64 同序；macOS `.dmg` → `.tar.gz`（含 universal 单候选回退）；Linux `.AppImage` → `.deb` → `.tar.gz`；无匹配时返回 `None` 并仍报告新版本。
- `check_for_updates` 走 `jobs::Runtime` 的独立取消通道（不影响 JDK 目录查询），退出时一并取消，`UpdateGuard` 保证计数在失败/取消后回落；`cancel_update_check` 供 UI 取消。
- `open_external_url` 双重校验：`validate_https`（仅 https、无凭据、无控制字符）+ 主机白名单（`github.com` 及其子域），随后经平台隔离的 `desktop::open_url` 打开（Windows 以单个 argv 传给 `explorer.exe`，不做 shell 解析）。
- 前端：`Settings` 新增「关于与更新」卡片（当前版本、检查/取消、新版本摘要、推荐资产、前往下载页、离线友好提示）；离线检查失败不会破坏页面其他状态。
- `plan/RELEASE_SIGNING.md`：记录未来启用 Tauri Updater 签名热更新的密钥生成、GitHub Secrets、`latest.json`、CI 注入与验收清单；明确 `v0.3.0` **未**启用静默自动更新。

### 依赖与离线约束

- 新增**唯一**外部 crate：`semver = "1"`（`1.0.28`，本地 Cargo 缓存已存在，仅由 `downloads` feature 启用）。`cargo check --workspace --all-targets --offline --locked` 与 `cargo test ... --offline --locked` 全部通过，未新增任何 npm 依赖。
- 未引入任何 i18n、HTTP 或 updater 插件类依赖。

### M10 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **118/118 通过**（src-tauri 6 + CLI 8 + core lib 91 + core integration 9 + shim forwarding 3 + project binding 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过（`gradle` 随 `manager`、`updater` 随 `downloads` 门控，Shim 依赖树不变） |
| `npm run typecheck` | 通过 |
| `npm test` | **14/14 通过** |
| `npm run build` | 1606 modules；JS 373.96 kB（gzip 109.82 kB） |

新增 17 项 Rust 测试：Gradle 9 项（预设脚本稳定性与仓库映射、幂等写入、预设切换、手工修改与外部脚本拒覆、compare-before-restore 恢复、原缺失脚本恢复、`GRADLE_USER_HOME` 与 caches 体积、`custom` 拒绝、备份落位与前缀）＋ Updater 8 项（tag 解析与非法容错、semver 比较含预发布与 build metadata、新/同/旧版本报告、按 OS/架构匹配资产与 universal 回退、JSON 可选字段与损坏输入、摘要截断、外部 URL 白名单、仓库 slug 校验）。全部测试使用临时目录与显式 Gradle home，**未读写真实 `~/.gradle`、`~/.m2`、`HKLM` 或用户终端 Profile**。

## 2026-12-10 · v0.3.0 M11 版本升级、双语文档与全量打包

### 版本统一

- 根 `Cargo.toml` 的 `[workspace.package] version`、`Cargo.lock`（`jdeck` / `jdeck-core` / `jdeck-shim` / `jdeck-cli` 四个成员）、`package.json`、`package-lock.json`（根与 `packages[""]` 两处）、`src-tauri/tauri.conf.json`、`src/App.tsx` 版本徽标全部为 `0.3.0`。
- 验证：`cargo run --offline --locked -p jdeck-cli -- --version` 输出 `jdeck-cli 0.3.0`；便携包 `manifest.json` 记录 `version: 0.3.0`、`target: x86_64-pc-windows-msvc`、`configuration: release`、`installer: false`。

### 文档

- `README.md` 全量重写为 `v0.3.0`：能力清单加入双语文档、Gradle 管家与更新检查；架构 mermaid 增加 `i18n` / `Updater` / `Mirrors` 节点；测试规模表更新为 118 Rust + 14 Node；安全与回滚边界新增 Gradle 与更新检查两节；新增 `RELEASE_SIGNING.md` 链接与 `README_EN.md` 顶栏互链。
- 新增 `README_EN.md`：与中文版章节一一对应的英文镜像（Capabilities / Pages / Architecture / Development / Offline gates / Test suite / Usage / CLI commands / Shim precedence / Safety and rollback boundaries / Build and release），顶栏回链 `README.md`。
- 新增 `CHANGELOG.md`：按 Keep a Changelog 结构完整记录 `v0.1.0`（2026-12-01，M1–M5，48 Rust + 6 Node）、`v0.2.0`（2026-12-09，M6–M8，96 Rust + 6 Node）、`v0.3.0`（2026-12-10，M9–M11，118 Rust + 14 Node），逐版本区分新增 / 变更 / 兼容性 / 安全 / 交付产物，并附「升级说明」矩阵（`v0.1.0`→`v0.2.0`、`v0.2.0`→`v0.3.0`、跨两级升级均无需迁移；降级因 `schema_version` 仍为 1 且 `language` 可被旧版本忽略而安全）与「未发布 / 计划中」清单。

### CI 同步（`.github/workflows/desktop.yml`）

- `checks` job 核对：`prepare-shim` → `cargo fmt --check` → `cargo check --workspace --all-targets` → `clippy -D warnings` → `cargo test --workspace` → `cargo check -p jdeck-core --no-default-features` → `npm run typecheck` → `npm test`（`tests/*.test.mjs` 已含 `i18n.test.mjs` 的 8 项词典一致性） → `npm run build` → 桌面 `custom-protocol` 构建 → 真实 JVM 11/21 热切换与 CMD 切换，`jdeck-cli` 由 `prepare-shim` 与 `cargo test --workspace`（CLI 集成测试）双重覆盖。
- `bundle` job 新增「Package portable ZIP」步骤（`runner.os == 'Windows'`，`package-portable.ps1 -Build`）与 `output/portable/**/*.zip` 上传；`release` job 增加 `installers/**/*.zip`，使 `v*` 标签的草稿 Release 与本地交付产物集合一致。
- 两个 `README` 的「构建与发布」段落同步说明便携 ZIP 由 CI 产出。

### M11 门禁（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `cargo fmt --all -- --check` | 通过 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **118/118 通过**（src-tauri 6 + CLI 8 + core lib 91 + core integration 9 + shim forwarding 3 + project binding 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 通过 |
| `npm run typecheck` | 通过 |
| `npm test` | **14/14 通过** |
| `npm run build` | 1608 modules；JS 373.96 kB（gzip 109.82 kB）、CSS 23.89 kB（gzip 5.45 kB） |

### 打包与产物校验

| 命令 | 退出码 | 真实结果 |
| --- | --- | --- |
| `node scripts/prepare-shim.mjs` | 0 | prepared `jdeck-shim` 407,552 字节、`jdeck-cli` 768,512 字节（`x86_64-pc-windows-msvc`） |
| `.\scripts\package-portable.ps1 -Build` | 0 | 便携 ZIP 生成，内含 prepared Shim / CLI 字节一致 |
| `npm run tauri -- build --bundles nsis,msi -- --offline --locked` | 0 | release 构建 3m53s；NSIS 与 MSI 各一，`beforeBuildCommand` 重新 prepare 后打包 |
| `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host` | 0 | 校验 packaged Shim / CLI（407,552 + 768,512 字节）与 prepared 一致；6 个安装器入清单，生成 `target/release/bundle/SHA256SUMS-x86_64-pc-windows-msvc.txt` |

| 最终交付产物 | 大小（字节） | SHA-256 |
| --- | ---: | --- |
| `output/portable/JDeck_0.3.0_x86_64-pc-windows-msvc_portable_aedba8174cdc.zip` | 3,056,994 | `98b7b583796322a6a83b947ddc6d46b8a818c1d7e8741c4289fee06fadb77e23` |
| `target/release/bundle/nsis/JDeck_0.3.0_x64-setup.exe` | 2,086,700 | `6c2d87975028ea930dc191e8f834d72c506663f293afb37707cfab268a0d8e3a` |
| `target/release/bundle/msi/JDeck_0.3.0_x64_en-US.msi` | 3,424,256 | `3670cc66b379932e491c4e4e03c193aeaf5170c0148f7e259ed308a48a436dce` |

摘要清单：`output/v0.3.0-windows-SHA256SUMS.txt`（仅锁定本次 `v0.3.0` 三个交付产物；verify-bundle 的通用清单仍按既有设计列出 bundle 目录内全部 exe/msi，含历史版本）。

### 便携包隔离冒烟

- 解压后内容：`JDeck.exe`（6,369,280 字节）、`jdeck-shim`（407,552）、`jdeck-cli`（768,512）、`Start-JDeck.cmd`、`manifest.json`、`README.txt`、`LICENSE`；`manifest.json` 的 `version` / `target` / `configuration` / `installer` 字段正确。
- 隔离 home + **`v0.2.0` 风格 `config.json`（无 `language` 字段）** 下运行包内 CLI：`--version` → `jdeck-cli 0.3.0`（退出 0）、`ls` 退出 0（空列表）、`doctor` 退出 0（score=61，只读，未写任何文件）；`current` 在无全局选择时退出 1 并输出 `No global JDK selected; select a JDK in JDeck first`。该组结果同时验证了 `v0.2.0` → `v0.3.0` 的配置向后兼容在 CLI 侧成立。
- 说明（如实记录，非本轮引入）：当 `JDECK_HOME` 指向完全空目录（无 `config.json`）时，`ls` / `current` / `doctor` 报 `I/O error: os error 2`。这是既有设计——CLI 假定 profile 已初始化，而 Shim / CLI 部署流程总会先写入 `config.json` 才会生成终端入口；本里程碑未改动该行为。

### 未在本机实机执行的事项（如实标注）

- macOS（arm64 / Intel / universal）与 Windows arm64 的原生构建未在对应 runner 上实机执行。
- 远程 GitHub Actions 未推送触发，CI 产物未核验；本轮仅静态核对工作流步骤与本地脚本一致。
- 签名证书与 Apple notarization 未配置；Tauri Updater 签名热更新按 `plan/RELEASE_SIGNING.md` 留待后续版本启用。
- 未执行 `git tag` / `git push`，也未创建 GitHub Release（按要求交由用户执行）。

## 2026-12-11 · v0.3.0 官网（`website/`）与 GitHub Pages 部署流水线

依据：[WEBSITE_PLAN.md](./WEBSITE_PLAN.md)。目标为「高颜值可交互官网 + 全自动 Pages 部署」，且对桌面端零影响。

### 交付内容

| 文件 | 作用 |
| --- | --- |
| `vite.config.website.ts` | 独立构建：`root: 'website'`、`base: WEBSITE_BASE ?? '/JDeck/'`、`outDir: '../dist-website'` |
| `tsconfig.website.json` | 官网独立类型检查（`noUnusedLocals` / `noUnusedParameters` 全开） |
| `package.json` | 新增 `web:dev` / `web:typecheck` / `web:build` / `web:preview`，未改动原有脚本 |
| `.gitignore` | 新增 `/dist-website/` |
| `website/index.html` | 完整 SEO Meta、Open Graph / Twitter 卡片、JSON-LD `SoftwareApplication`、首帧前置主题与语言脚本、`noscript` 兜底 |
| `website/public/` | `favicon.svg`（矢量 Logo）、`og-cover.svg`（1200×630）、`404.html`（独立深色回退页）、`site.webmanifest` |
| `website/src/styles.css` | Tailwind v4 token 层：暗/亮双主题变量、玻璃拟态、聚光灯 `::before/::after`、点阵星云、`prefers-reduced-motion` 全局降级 |
| `website/src/i18n/zh.ts` + `en.ts` | 219 个 Key，`en.ts` 声明为 `Messages` 类型，缺/多 Key 直接编译失败 |
| `website/src/i18n/index.ts` | React 无关的 `resolveLocale` / `translate` / `formatMessage`，测试与运行时共用同一实现 |
| `website/src/lib/github.ts` | Release 拉取（5 秒超时）、资产按 OS/架构/安装类型分类、Star 数、`v0.3.0` 静态兜底 |
| `website/src/lib/prefs.ts` | 主题与语言的 `localStorage` 持久化（隐私模式下静默失败） |
| `website/src/components/` | `Navbar` `Hero` `InteractiveDemo` `BentoFeatures` `Architecture` `Comparison` `DownloadSection` `Footer` + 共用 `SectionHeading` |
| `.github/workflows/pages.yml` | `configure-pages@v5` → `upload-pages-artifact@v3`（`dist-website`）→ `deploy-pages@v4` |
| `tests/website.test.mjs` | 14 项官网专项测试 |

### 关键实现说明

- **InteractiveDemo 状态机**：`activeJdk` / `project` / `shell` 三态推导「生效 JDK」，命令按类型流式写入（命令行逐字符打字 11 ms/字，输出行 90 ms/行）；进入 `legacy-erp` 命中 `.java-version`、`cloud-api` 命中 `config.json → projects`，离开目录恢复全局；在项目内切换全局 JDK 会给出「项目绑定优先」告警；`sessionRef` 令牌保证切换/卸载时旧动画立即失效，全部计时器可被打断；`prefers-reduced-motion` 下直接写入终态。
- **自动演示**：四幕脚本（全局 21 → 进入 legacy-erp/8 → 回到全局 → 全局切 25），每幕重置终端，可随时停止。
- **i18n**：默认按 `navigator.language` 匹配，切换写入 `localStorage`，`document.documentElement.lang` 同步；终端历史在切换语言时按当前状态重放，避免中英混排。
- **GitHub 数据**：首屏立即用兜底数据渲染，`fetchLatestRelease` / `fetchStars` 均为永不 reject 的 Promise；`ok: false`、超时、HTML 错误页、字段缺失一律回退；`.sig` / `SHA256SUMS` / 源码包不会被当成安装包。
- **视觉**：默认深空暗黑（`#060913`）叠加点阵与三团星云；卡片为 `rgba(15,23,42,0.55)` + 1px 极细边框 + 鼠标跟随径向聚光灯（`--mx/--my` 由单个 `mousemove` 写入，配合 `isolation` 与 `mask-composite` 描边）；所有动效仅用 transform/opacity。

### 与桌面端解耦（重要）

- 官网源码、构建配置、类型配置、测试与产物目录全部独立；`src/`、`src-tauri/`、`crates/` 未做任何代码改动。
- **Tailwind v4 会从仓库根自动扫描**，实测会把官网的工具类打进桌面端 CSS：加入官网后桌面端 CSS 由 25.94 kB 增至 46.56 kB。经用户确认后，在 `src/styles.css` 第 2 行增加一行构建期指令 `@source not "../website";`（无运行时语义、不影响任何选择器）。实测加入后桌面端产物哈希与「无官网时」完全一致：`dist/assets/index-Cb4A53MG.css` 25.94 kB（gzip 5.71 kB），`index-Bemt5t0c.js` 373.96 kB（gzip 109.82 kB）。
- 无关库新增：全程未执行 `npm install`，仅使用仓库已安装的 react 19.3.1 / vite 6.4.6 / tailwindcss 4.3.5 / lucide-react 0.468.0 / typescript 5.9.3。

### 门禁结果（全部退出码 0）

| 命令 | 结果 |
| --- | --- |
| `npm run web:typecheck` | 通过 |
| `npm run web:build` | 1593 modules；JS 326.55 kB（gzip 97.60 kB）、CSS 47.84 kB（gzip 9.54 kB）、`index.html` 4.99 kB |
| `npm test` | **28/28 通过**（原有 14 + 官网新增 14），0 failed |
| `npm run typecheck` | 通过（桌面端） |
| `npm run build` | 1608 modules；JS 373.96 kB（gzip 109.82 kB）、CSS 25.94 kB（gzip 5.71 kB），与官网加入前字节一致 |

### `dist-website/` 产物校验

- 目录内容：`index.html`、`404.html`、`favicon.svg`、`og-cover.svg`、`site.webmanifest`、`assets/{index-*.js, style-*.css}`。
- `index.html` 中全部绝对引用均为 `/JDeck/` 前缀：`/JDeck/favicon.svg`、`/JDeck/site.webmanifest`、`/JDeck/assets/index-*.js`、`/JDeck/assets/style-*.css`；无未加前缀的根绝对路径。
- 桌面端 `dist/index.html` 仍为 `/assets/...`，未受影响。

### 交互与响应式实测（Chrome headless + CDP，非人工目测）

- 视口 1440×1000 与 390×844 各全量渲染；`documentElement.scrollWidth === clientWidth`（1440/1440、390/390），**无横向溢出**。
- 实测点击 Java 17：终端输出 `17.0.13` + `where java` + `JAVA_HOME` + `来源：global_jdk_id`；点击 `legacy-erp`：提示符变为 `C:/Users/dev/workspace/legacy-erp>`，`java -version` 变 `1.8.0_432`，来源 `.java-version`，左栏 `legacy-erp` 高亮、Java 8 标「使用中」、右栏页脚显示「全局 · 21」。
- 亮/暗主题、中/英切换、移动端导航（语言开关常驻 + 折叠菜单）均截图核对；架构区两张卡片高度实测 `[333, 333]` 一致。
- 断网/限流路径：`fetchLatestRelease` 失败时页面正常渲染并展示 `v0.3.0` 兜底与「GitHub 不可达或限流」提示，无白屏。

### 未执行 / 需用户完成的事项

- 未执行 `git add` / `git commit` / `git push`；未在 GitHub 上开启 Pages；远程 Actions 未触发，`pages.yml` 仅做 YAML 结构与官方 Action 版本核对。
- 截图证据保存在 `output/website-shots/`（已被 `.gitignore` 忽略，不入库）。

## 2026-12-12 · v0.4.0 M12 运行中 JVM 进程雷达

本节新增，不改动上文任何历史记录。

### 后端
- 新增 `crates/jdeck-core/src/jvm.rs`（`manager` feature 门控）：Windows 通过只读系统 CIM 查询 `Win32_Process` 的 java/javaw 进程并解析 `netstat -ano -p tcp` 监听端口；macOS 通过 `ps -axo pid=,rss=,args=` 与 `lsof -F pn` 完成同等工作；其他平台返回空列表。
- 纯函数 `parse_command_line` / `parse_netstat_ports` / `parse_lsof_ports` / `is_java_executable` 覆盖 `-jar`、主类、`-cp` / `--add-opens` 跳参、`-Xmx` / `-Xms` / Spring profile / `server.port` 与端口输出解析；`ExecutablePath` 反推 JDK 根目录并与已安装 JDK 匹配。
- `terminate_jvm_process` 在发信号前重新扫描并二次确认 PID 仍是 java/javaw（Windows `taskkill`、macOS `kill -TERM/-KILL`）；`capture_thread_dump` 只调用该 JVM 自己的 `jstack` / `jcmd`，10 秒超时 + 16 MiB 上限；`save_thread_dump` 写入隔离的 `<JDECK_HOME>/dumps/`。
- 新增 IPC：`list_jvm_processes` / `terminate_jvm_process` / `capture_thread_dump` / `save_thread_dump`。
- 前端新增 `src/pages/Processes.tsx` 与侧边栏「进程雷达」：搜索过滤、手动刷新、5 秒自动刷新（离开页面自动清除定时器）、端口/内存/JDK/参数徽章、命令行展开与复制、Thread Dump 查看/复制/保存弹窗、终止二次确认弹窗。全部文案补齐中英词典。

### 测试与门禁
- 新增 5 项 Rust 单元测试（命令行解析 2、端口解析 1、非 Java PID 拒绝终止 1、内存徽标 1）与 2 项隔离集成测试（受控非 Java 子进程不被发信号、dump 仅写临时 home）；原有 118 项与 28 项 Node 测试未放宽、未 ignore。
- 门禁：fmt / clippy `-D warnings` / `cargo test --workspace --offline --locked --no-fail-fast` / no-default-features check / typecheck / npm test / build 全部退出 0；Rust 合计 125 项通过，Node 28/28 通过。

## 2026-12-12 · v0.4.0 M13 Maven 多版本安装与 Shim 热切换

本节新增，不改动上文任何历史记录。

### 配置与后端
- `model.rs` 新增 `MavenInstall` / `MavenSource`，`Config` 增加 `mavens`、`active_maven_id`、`mavens_dir`，`Project` 增加 `maven_id`，全部 `#[serde(default)]`，`schema_version` 保持 `1`；`validate()` 覆盖 ID/路径去重、激活引用与项目绑定引用。
- `maven.rs` 新增 `parse_maven_core_version`、`import_maven`（幂等、精确版本）、`maven_catalog`（3.9.9 / 3.9.8 / 3.8.8 / 3.6.3，官方与镜像地址 + `.sha512` sidecar）、`install_maven`（代理/进度/取消/SHA-512/bsdtar 路径穿越防护/隔离提交与失败回滚）、`activate_maven`、`remove_maven`（保护激活与项目绑定；托管项删除目录，导入项仅删记录）与 `list_mavens` / `active_maven`。
- 为兼容既有部署，`selection::SHIM_TOOLS` 在 `JAVA_TOOLS` 后追加 `mvn`；`shims.rs` 同时识别旧 manifest 并原地升级，部署清单与允许列表包含 `mvn`。
- `jdeck-shim` 的 `mvn` 转发按 `JDECK_MAVEN_VERSION` > 项目绑定 `maven_id` > `active_maven_id` 解析，注入 `M2_HOME` / `MAVEN_HOME` 与 `JAVA_HOME`，透传参数、标准流与退出码；`jdeck-cli` 新增 `maven ls` / `maven current` / `maven use`。
- 新增 IPC：`list_mavens`、`active_maven`、`maven_catalog`、`import_maven`、`install_maven`、`cancel_maven_install`、`activate_maven`、`remove_maven`、`open_maven_directory`；安装进度经 `maven-install-progress` 事件流式推送。
- 前端 Build tools → Maven 顶部新增「Maven 版本管理」：当前激活、已安装列表、导入/在线安装/启用/打开目录/移除、镜像开关、实时进度与取消；补齐中英词典。

### 测试与门禁
- 新增 7 项 Rust 单元测试（版本解析、导入幂等、激活/删除保护、目录/catalog 校验、Maven 优先级）与 1 项真实隔离 `mvn` Shim 集成测试（`3.6.3 → 3.9.9 → 3.6.3` 热切换及变量注入）。为兼容新字段，5 处既有测试的 `Project` 字面量仅机械补 `maven_id: None`，断言与 118 项基线未放宽。
- 门禁：fmt / clippy `-D warnings` / workspace test / no-default-features check / typecheck / npm test / build 全部退出 0；Rust 合计 134 项通过，Node 28/28 通过。

## 2026-12-12 · v0.4.0 M14 命令面板、脱敏快照与发布交付

本节新增，不改动上文任何历史记录。

### 前端与快照
- 新增零依赖 `CommandPalette.tsx`：全局 `Ctrl/Cmd+K` 与侧边栏入口、子序列模糊搜索、`↑`/`↓`/`Enter`/`Esc`、自动滚动聚焦；覆盖 JDK/Maven 切换、镜像预设、页面跳转、绑定项目目录、重新扫描、主题/语言与体检。
- 新增 `snapshot.rs`：白名单导出（仅版本/厂商/架构/激活标记、镜像与偏好，绝无路径、用户名、代理凭据）、差异预览（ready/missing/pending）、勾选应用（镜像与偏好复用既有备份事务，仅激活已就绪版本）与快照文件校验；Settings 增加「环境快照与换机迁移」卡片（导出/复制/下载、导入预览、勾选应用、缺失版本下载引导）。

### 版本与文档
- 全项目版本统一 `0.4.0`（`Cargo.toml`、`Cargo.lock` 四个工作区成员、`package.json`、`package-lock.json`、`tauri.conf.json`、`App.tsx` 徽标、官网兜底与 JSON-LD）。
- 更新 `README.md`、`README_EN.md`、`CHANGELOG.md` 与本文件；官网特性文案同步，未新增任何 npm 依赖。

### 测试与门禁
- 新增 4 项快照测试（脱敏断言、差异预览、勾选应用与损坏输入、UTC 时间戳）。Rust 合计 137 项通过，Node 28/28 通过；全部门禁退出码 0。

### v0.4.0 最终门禁与发布交付

| 命令 | 结果 |
| :--- | :--- |
| `cargo fmt --all -- --check` | 退出 0 |
| `cargo clippy --workspace --all-targets --offline --locked -- -D warnings` | 退出 0，零警告 |
| `cargo test --workspace --offline --locked --no-fail-fast` | **137/137 通过**（src-tauri 6 + CLI 8 + core lib 107 + core integration 9 + JVM 守卫 2 + shim forwarding 3 + 项目绑定 1 + Maven 热切换 1），0 failed，0 ignored |
| `cargo check -p jdeck-core --no-default-features --offline --locked` | 退出 0 |
| `npm run typecheck` / `npm test` / `npm run build` | 退出 0；Node 28/28，Vite 1610 modules（JS 410.18 kB / gzip 118.02 kB） |
| `npm run web:typecheck` / `npm run web:build` | 退出 0；1593 modules（JS 326.74 kB / gzip 97.71 kB） |

| 命令 | 退出码 | 结果 |
| :--- | --- | :--- |
| `node scripts/prepare-shim.mjs` | 0 | prepared shim 424,448 字节、CLI 813,056 字节 |
| `.\scripts\package-portable.ps1 -Build` | 0 | 便携 ZIP 生成，manifest version `0.4.0` |
| `npm run tauri -- build --bundles nsis,msi -- --offline --locked` | 0 | NSIS 与 MSI 各一，`beforeBuildCommand` 重新 prepare 后打包 |
| `node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host` | 0 | packaged Shim / CLI 与 prepared 字节一致；8 个安装器入通用清单 |

| 最终交付产物 | 大小（字节） | SHA-256 |
| :--- | ---: | :--- |
| `output/portable/JDeck_0.4.0_x86_64-pc-windows-msvc_portable_2b9473e6b997.zip` | 3,242,146 | `3998e9faeeea19bb22bb1130823466b632b60c043065186a819c390db0a74d3b` |
| `target/release/bundle/nsis/JDeck_0.4.0_x64-setup.exe` | 2,210,215 | `4cacb482d1d5c19d4278554e19e3c21aad0d26f19c1020824fcc8f0c2e9a008a` |
| `target/release/bundle/msi/JDeck_0.4.0_x64_en-US.msi` | 3,608,576 | `8ccfc6b65357e55339ebda9e96a63c522d66ddc3b7ab224faa1ef860ff789359` |

摘要清单：`output/v0.4.0-windows-SHA256SUMS.txt`（无 BOM、相对仓库根路径，可在仓库根用 `sha256sum -c` 直接校验三件产物，均返回 OK；verify-bundle 的通用清单仍按既有设计列出 bundle 目录内全部历史安装器）。

打包后两处收尾修正均已纳入上述产物：`MavenCatalogEntry` 新增 `mirror_checksum_url`，镜像下载改用镜像自身的 `.sha512` sidecar 校验；侧边栏命令面板快捷键提示改为 `Ctrl/Cmd K`。修正后重新执行全部门禁（含 fmt / clippy `-D warnings` / 137 项 Rust / no-default check / 28 项 Node / 桌面与官网构建）均退出 0；曾出现的一次 `mirror_url` move-borrow 编译错误已修复，且不再以管道尾命令的退出码掩盖上游失败。随后重新执行 `prepare-shim` → `package-portable.ps1 -Build` → `tauri build --bundles nsis,msi` → `verify-bundle`，后者确认 packaged Shim / CLI 与 prepared 字节一致（424,448 + 813,056）。三件产物的哈希取自这次最终重建。

便携包隔离冒烟：解压到 `output/v040-smoke-final/`，`manifest.json` 为 `version: 0.4.0` / `target: x86_64-pc-windows-msvc`；在隔离 `JDECK_HOME` / `USERPROFILE` 下运行包内 CLI，`--version` 输出 `jdeck-cli 0.4.0`，`maven ls` 退出 0，`--help` 包含三个 maven 子命令。未触碰真实 JVM、真实 `~/.m2` / `~/.gradle` 或 HKLM；未执行 git tag / commit / push。
