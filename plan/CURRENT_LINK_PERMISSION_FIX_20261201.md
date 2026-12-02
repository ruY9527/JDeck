# 启用 JDK 时 current 目录联接被拒绝

## 现象与原因

用户在 `output/desktop-validation-20261201/` 的测试实例中点击启用，收到 `FSCTL_SET_REPARSE_POINT ... 拒绝访问 (os error 5)`。该配置的 `sync_system_java_home` 为 false，`global_jdk_id` 仍为 null，证明失败之前没有提交 JDK 切换。

Windows 拒绝了新 Junction 操作。原代码把固定路径建立当作所有启用操作的强制前置条件；即便未要求 JAVA_HOME 同步，也阻止了本可独立工作的 Shim 切换。不能仅凭 os error 5 判断具体是进程限制、ACL 还是其他 Windows 策略，因此没有自动提权或更改系统权限。

## 修复

- 新增桌面启用入口 `activate_for_desktop`；原 `activate` 保持严格事务语义，原始 Junction 测试和 Doctor 固定路径修复仍要求真正成功。
- 只在原生目录联接返回明确 PermissionDenied、未开启 JAVA_HOME 同步、且 current 完全不存在时，允许只提交 Shim 选择。
- 将 `current_link_warning` 持久化到配置，并在 Installed 与 Doctor 展示；不会把固定路径描述为已建立。以后链接真正建立后清空警告。
- 已有 current（包括真实用户目录、旧链接、坏链接）时不得使用该路径；其他 I/O 或逻辑错误也不得使用该路径。开启 JAVA_HOME 同步时仍完整失败并保留之前状态。
- 保留 Windows 原生错误类型，界面错误提供可读的操作说明与原始错误码。
- 新增 `scripts/start-jdeck.ps1`：从常规 PowerShell 启动最新构建，使用正常用户配置；支持 `-Build` 与显式 `-ProfileDirectory`。启动目录按版本分开，避免覆盖仍在使用的旧实例。

## 验证

三项新增回归测试通过：可选新链接拒绝时提交 Shim；严格启用与 JAVA_HOME 同步仍失败；已有 current 与其他错误不得降级且用户数据保留。

实际执行：

```powershell
cargo run --offline --locked -p jdeck-core --example shim_hot_switch -- src-tauri/binaries/jdeck-shim 'C:/Program Files/Microsoft/jdk-11.0.16.101-hotspot' D:/software_env/jdk21 --shim-only
```

退出码 0：在同一父进程和同一 PATH 下，通过新的桌面启用事务实际运行 Java 11.0.16.1 → 21 → 11.0.16.1；每轮都有固定路径未就绪提示，java.home 都准确匹配目标。日志：`output/verification/current-link-fix-hot-switch.log`。

该结果证明 Shim 启用路径可用，不代表当前环境已允许 Junction、用户 PATH 写入或 JAVA_HOME 同步。没有修改真实用户环境，没有跳过原有系统测试。

完整复验：`./scripts/verify-project.ps1 -ContinueOnFailure`，日志 `output/verification/20261201-022424-226/`。Rust 46 项中 44 通过、2 项原有 HKCU / Junction 系统权限测试失败、0 忽略；6 项 Node 测试、格式、check、Clippy、前端生产构建、桌面构建和资源检查均通过。Windows x64 Shim 为 406528 字节。总脚本准确返回非零。

使用最新程序：先从旧实例托盘退出，再在项目根目录的常规 PowerShell 运行 `./scripts/start-jdeck.ps1`。不要继续点击旧测试目录的 exe；新入口不会覆盖或强制关闭旧程序。`-PrepareOnly` 可只准备并输出最新可执行文件路径，不启动窗口。
