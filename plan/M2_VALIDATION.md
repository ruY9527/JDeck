# M2 实施与验收

唯一设计依据：[JDeck_Plan.md](./JDeck_Plan.md) 第 3.2、3.4 节及 M2 里程碑。M1 已在进入 M2 前完成全部六项真实验收。

## 完整离线门禁

在有正常 Windows 用户系统调用权限的宿主机 PowerShell 中执行：

```powershell
.\scripts\verify-m2.ps1 `
  -JdkA 'C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot' `
  -JdkB 'D:\software_env\jdk21'
```

脚本不做网络预检，不访问新 crate。按顺序执行格式、workspace check、Clippy、全部测试、精简 core check、Shim release 构建、前端类型和生产构建，最后实际调用两个 JVM 并检查 current 链接。任何失败都返回非零并记入 `PROGRESS.md`。两条 JDK 路径可换成当前机器的真实安装目录。

系统测试在独立临时目录创建/切换/回退 Junction，并在 `HKCU\Software\JDeckTests\<unique-id>` 做注册表值往返与恢复测试。不会改写测试宿主的 `HKCU\Environment\Path`；临时注册表叶子项在测试结束时清理。

当前会话的系统调用限制见 `PROGRESS.md`。完整门禁中的 Junction/注册表测试保持启用，不因权限不足而伪装成通过。

## 已实现的入口

| 入口 | 行为 |
| --- | --- |
| `selection::resolve` | 环境变量 → 最近父目录版本文件 → 最长匹配项目映射 → 全局 JDK |
| `shims::deploy` | 部署 13 个代理命令；Windows 硬链接优先、复制兜底；macOS 相对 symlink；幂等更新，保护未知文件 |
| `shims::activate` | 验证目标 JDK，更新 current Junction/symlink 与全局配置；失败回退；可选同步用户 JAVA_HOME |
| `shims::install_environment` | Windows 仅用户级 PATH；macOS 带标记的 Shell 配置块；先备份后修改 |
| `environment::restore` | 从受控备份恢复；已恢复时幂等；发现用户后续修改则拒绝覆盖 |

`Activation.environment_backup` 和 `EnvironmentReceipt.backup_path` 可供后续 UI 提供回退入口。管理 API 的目标 JDeck home/profile home 必须为绝对路径。`activate` 的 JAVA_HOME 同步由配置开关控制，默认关闭。

## 版本选择协议

- `JDECK_JAVA_VERSION` 接受已安装 JDK 的精确 ID、主版本（例如 `21`）或版本前缀（例如 `17.0`、`1.8`）；同前缀按数字版本选择最新安装。
- 每层目录先检查 `.java-version`，再检查 `.jdeck.json`；先找到的最近目录生效。
- `.java-version` 支持空行与 `#` 注释，使用第一个非空版本行。
- `.jdeck.json` 使用 `{"jdk_id":"..."}` 或 `{"java_version":"21"}`；`version` 是 `java_version` 的别名。两个选择字段不能同时存在，拼错字段或显式指定无效版本会明确报错。
- 项目映射按路径组件边界匹配，最深路径优先；Windows 忽略路径大小写，`repo` 不会匹配 `repo-other`。
- 无效的显式选择不会悄悄落到全局版本。

## 原生转发与依赖

Shim 从 argv[0] 识别命令，保留原生 OS 字符串参数，继承标准输入/输出/错误句柄，只在子进程覆盖 JAVA_HOME。Windows 保留完整进程退出码；macOS 使用 exec，保留进程和信号语义。硬链接/符号链接递归转发被文件身份检查阻止。

core 的 `manager` 功能隔离了扫描、文件锁、安装与系统 API；独立 release Shim 关闭该功能。运行依赖只剩共享 core 的 serde、serde_json、thiserror 和标准库；没有 Tauri、HTTP 客户端或注册表管理依赖。M2 使用的 windows-sys 0.61.2、winreg、tempfile、fs2 均已存在于 M1 缓存，所有依赖解析与构建均使用 offline。

```powershell
cargo tree -p jdeck-shim --offline -e normal
cargo check -p jdeck-core --no-default-features --offline
```

## 实机切换诊断

只验证 Shim/config 路径，不改注册表和 current 链接：

```powershell
cargo run --offline -p jdeck-core --example shim_hot_switch -- `
  .\target\release\jdeck-shim.exe `
  'C:\Program Files\Microsoft\jdk-11.0.16.101-hotspot' 'D:\software_env\jdk21'
```

加 `--with-current` 会通过完整 `shims::activate` 事务并检查 current 指向。两种模式都创建独立临时配置，一个父进程只配置一次子进程 PATH，然后依次切换 11 → 21 → 11，核对 JVM 报告的 java.home 和 java.version。输出的耗时包含 JVM 启动，不能当作纯 Shim 开销。

首次将 Shim 接入 PATH 时，已经运行的 Shell 需要一次性加载新 PATH；此后更换 JDK 只读新配置，无需再重启 Shell。Windows 系统级 PATH 可能先于用户级 PATH；本实现遵守只修改 HKCU 的边界，系统级 Oracle 抢占由后续 Doctor 检测指导处理。

## 当前平台验证边界

macOS 扫描、目录链接与 Shell 接入在 `target_os = "macos"` 模块中；Shell 文本、真实文件读写、备份恢复、外部修改保护在当前 Windows 主机有自动化测试。macOS 的原生编译与运行仍须在 macOS 主机验证，不能用 Windows 的结果替代。

Windows current 更新采用暂存链接和可回退的重命名；current 可能有短暂重命名窗口。Shim 直接使用配置中的真实 JDK 路径，配置文件使用原子替换。发布和升级期间的进程崩溃恢复、安装包集成与更严格的性能测量属于后续验证项。

原生 Windows 结构与通知 API 依据：[Mount Point Reparse Data Buffer](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-fscc/ca069dad-ed16-42aa-b057-b6b207f447cc)、[WM_SETTINGCHANGE](https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-settingchange)。
