# M3–M5 宿主机验收

唯一设计依据为 [JDeck_Plan.md](./JDeck_Plan.md)，实际结果见 [PROGRESS.md](./PROGRESS.md)。代码落地、编译通过与完成阶段验收是不同状态；不能用本清单替代真实结果。

**最新结果以 [M3_M5_STATUS_20261201.md](./M3_M5_STATUS_20261201.md) 为准。** 本轮已真实操作窗口完成 JDK 切换、Shim 验证、深色与 system 主题保存，操作 Doctor 和下载页；优化 Release 程序成功启动、扫描、保存设置并正常退出，已生成便携 Release 包。托盘菜单双向联动、在线安装、NSIS/MSI 与跨平台 CI 仍有明确未完成项。下文较早的授权超时是历史状态，不再概括本轮所有原生界面操作。

2026-12-01 继续实施结果见 [本轮记录](./M3_M5_CONTINUATION_20261201.md)：新增任务顺序与历史恢复、原生主题同步、架构与资源检查、安装器摘要和正式标签在线门禁。最新 Rust 测试 41/43 通过，原有两项系统权限失败保留；6 项 Node 测试通过。最新窗口已观察，点击访问授权超时；在线安装与 NSIS 仍受 DNS 阻塞。

同日后续 [current 权限修复](./CURRENT_LINK_PERMISSION_FIX_20261201.md) 已重新构建：最新 Rust 测试为 44/46 通过（原有两项失败保留），并在原生 Junction 仍被拒绝的环境下，通过桌面 Shim 启用事务完成真实 11→21→11。Windows 启动入口为 `./scripts/start-jdeck.ps1`；固定 JAVA_HOME 路径是否可用仍需单独核实。

## 自动检查

在项目根目录的常规 PowerShell 会话运行：

```powershell
.\scripts\verify-project.ps1
```

该脚本依次准备随应用打包的 Shim、检查格式、工作区编译、Clippy、全部 Rust 测试、最小 core、实机扫描、前端类型与构建、嵌入前端的桌面二进制、只读 Doctor。默认遇到失败停止，不会自动忽略系统调用失败。可用 `-ContinueOnFailure` 收集所有结果，最终仍返回非零。日志与准确退出码存储在 `output/verification/<UTC时间>/results.json`。

如果本机 rustup 本体崩溃，先在当前终端使用项目已有的兼容入口；不修改系统文件：

```powershell
$workingRustup = .\scripts\resolve-rustup.ps1
$env:PATH = (Split-Path -Parent $workingRustup) + ';' + $env:PATH
```

M2 的真实双 JDK / current 联动验收仍需通过 [M2_VALIDATION.md](./M2_VALIDATION.md) 中的命令。

## M3 原生窗口与托盘

```powershell
npm run tauri -- dev
```

1. Installed 显示完整 JDK；本机 Microsoft 11 应被识别，残缺的 Azul 15 应提示缺少 `lib/modules`。
2. 在窗口启用 JDK，核对托盘选中项与 Installed 的当前卡片；再从托盘切换另一个版本，确认窗口同步。
3. 在 Settings 初始化用户 PATH；首次新开一个终端。保留该终端，依次切换 11 → 21 → 11，每次执行 `java -version`，不重启终端。
4. 在浅色、深色、跟随系统之间切换；关闭到托盘后再次打开窗口，检查显示与设置持久化。
5. 启用用户 JAVA_HOME 同步时，确认值指向 JDeck current；关闭同步不会自动覆盖现有值，可在 Doctor 恢复对应备份。
6. 验证文件夹选择、复制 JAVA_HOME、打开目录。导入项删除应只取消登记，托管项删除需要确认；当前启用项不得删除。
7. 验证关闭到托盘、托盘退出与登录启动；退出时下载应取消并收尾。

当前工作会话已观察到原生 JDeck 窗口启动；界面自动操作授权等待超时，未完成点击链路与托盘交互验收。不要因此填写通过。

## M4 在线安装与 Doctor

```powershell
.\scripts\verify-project.ps1 -Online -Proxy http://127.0.0.1:7897
```

在线项使用隔离配置，真实查询 Foojay v3 的本机架构 Temurin JDK 17；仅在列表为空时依次尝试 Temurin 21、Microsoft 21。网络或协议失败直接报错。下载、验证 SHA-256、解压、登记后执行该 JDK 的 `java -version`；不会启用它或改用户 PATH。省略 `-Proxy` 则直连。Cargo `--offline` 仅禁止拉取 Rust 依赖，不会禁用业务 HTTPS 请求。

GUI 检查所有版本 Tabs、六家发行商筛选、搜索、HTTP / SOCKS5、下载进度和速度、取消与重试。没有 SHA-256 的发行包必须拒绝安装；校验错误不得注册 JDK。关闭窗口到托盘后，后台下载需继续；退出应用会先取消原生下载进程，再清理暂存区。

Doctor 检查用户持久化 PATH 与应用继承的 PATH；不要将两者混为一谈。Windows 机器级 PATH 抢占只提供手动指引，不写 HKLM。对可修复项重复执行，确认没有重复 PATH / Shell 块；恢复后应回到原环境，遇到后来人工编辑必须拒绝覆盖。macOS 还需要实测 `.zshrc` / `.bash_profile`、注释块之外的硬编码 JAVA_HOME 和 `.jdk/Contents/Home`。

本会话直连 Foojay 返回 DNS 解析失败；7897 返回无法连接代理。实际完整在线安装尚未通过，本地真实 ZIP / tar.gz 测试不等于线上安装验收。

## M5 构建矩阵与分发

| 平台 | 目标 | 预期产物 |
| --- | --- | --- |
| Windows x64 | x86_64-pc-windows-msvc | NSIS exe / MSI |
| Windows arm64 | aarch64-pc-windows-msvc | NSIS exe |
| macOS Apple Silicon | aarch64-apple-darwin | app / dmg |
| macOS Intel | x86_64-apple-darwin | app / dmg |
| macOS Universal | universal-apple-darwin | app / dmg，包含 Universal Shim |

对应 [desktop.yml](../.github/workflows/desktop.yml) 先在四种原生 runner 上运行编译与全部测试，全部通过后启动五组打包。在线实包验收可在 workflow_dispatch 时勾选，`v*` 标签强制在线验收。打包后检查 Shim 架构、资源一致性和应有安装器，生成每个目标的 SHA-256 摘要；推送标签只创建草稿 Release。当前工作区未连接远程仓库，未触发 CI，也没有发布正式版本。

本地可先验证调试安装器链路，避免完整 release 优化耗时：

```powershell
npm run tauri -- build --debug --bundles nsis -- --offline --locked
```

正式打包去掉 `--debug`；macOS 可选 `--target universal-apple-darwin` 并设置同值 `JDECK_BUILD_TARGET`。初次准备 NSIS / WiX 仍需网络或已缓存的官方工具链。

正式验收须在全新用户环境安装、启动和卸载，确认资源中的 Shim 可独立部署、current 链接正确、下载与取消、托盘同步、环境备份恢复。签名和 Apple notarization 尚未配置，不将未签名产物描述为已完成正式分发。
