# CMD 未随 JDeck 切换的原因与接入

## 本机实际原因

2026-12-01 检查时，应用配置已选 Microsoft JDK 11，但 `where java` 首项为 `D:\software_env\jdk21\bin\java.exe`。机器级 PATH 包含多条 JDK 21 路径，用户与进程 PATH 都没有 JDeck shims。该 CMD 没有经过 JDeck，当然不会读取应用选择。

`current` 联接与 CMD 搜索路径是两个问题：联接服务于固定 JAVA_HOME；原生 Shim 根据自己的配置选择 JDK，不依赖 current。当前进程的环境变量也不会因其他程序更新注册表而自动刷新。

## 立即接入已有 CMD

在需要使用的 CMD 执行一次：

```bat
set "PATH=E:\thesis-code\gemini_env\other_action_solution\JDeck\output\desktop-validation-20261201\profile\shims;%PATH%"
where java
java -version
```

`where java` 首项必须是该配置的 `shims\java.exe`。之后保留同一 CMD，在 JDeck 中选择另一版本，再执行 `java -version`；无需再次设置 PATH 或重开窗口。如果当前项目有 `.java-version` / `.jdeck.json`，或会话指定 `JDECK_JAVA_VERSION`，这些显式选择仍优先于全局版本。

## 让以后新开的普通 CMD 自动接入

在项目根目录的常规 PowerShell 中运行一次：

```powershell
.\scripts\setup-cmd-integration.ps1 -ProfileDirectory '.\output\desktop-validation-20261201\profile' -Install
```

此操作只设置 HKCU 的 `Software\Microsoft\Command Processor\AutoRun`，在每个新 CMD 中将本配置的 shims 放到 PATH 最前；不修改机器 PATH、JAVA_HOME 或系统权限。原有 AutoRun 内容保持在前，追加带文件存在检查的 JDeck 调用；原类型与内容会备份到 profile/backups 和 receipt。若原命令直接退出 CMD，后续 JDeck 调用可能不会执行，需要用户检查原命令。

重新打开一次普通 CMD（不加 `/D`），确认 `where java` 的首项。之后这个窗口内可持续切换。已有 CMD 仍需使用上一节的命令；PowerShell、IDE 和 Maven 的 JAVA_HOME 不由这个 CMD 接入动作改变。

去掉 `-Install` 只准备并校验 hook，不访问注册表。重复安装无重复内容；hook 重复执行不会重复前置 PATH。更换配置前应先移除旧接入；删除 output 配置目录会失去此接入，当前说明使用的是正在运行的实际配置。

恢复原 CMD 启动项：

```powershell
.\scripts\setup-cmd-integration.ps1 -ProfileDirectory '.\output\desktop-validation-20261201\profile' -Remove
```

恢复前检查当前 AutoRun 与当时安装结果一致，若后续被手动或其他程序修改则拒绝覆盖。

## 软件与辅助入口

- Installed 新增终端接入卡片，显示应用启动时继承的 Java 路径；该值不能代表用户所有已打开 CMD。
- 新增“打开 Java CMD”，为子 CMD 显式传递前置 shims 的 PATH；清除会话版本覆盖，方便验证全局选择。
- 新增“复制已有 CMD 接入命令”；“已激活”改为“已选择”，“验证 Java”改为“验证 Shim”，避免误判外部终端是否就绪。
- 脚本入口：`scripts/open-jdeck-cmd.ps1 -ProfileDirectory <配置目录>`。

## 实际验证与限制

1. 原继承 PATH 下真实 CMD 输出 JDK 21；显式前置正在使用的 shims 后，真实 CMD 输出 Microsoft 11.0.16.1，且 `where java` 首项正确。
2. `validate_cmd_switch` 在一个实际持续运行的 CMD 内，保持同一 PATH，使用桌面启用事务完成 11.0.16.1 → 21 → 11.0.16.1。日志：`output/verification/real-cmd-switch.log`。
3. 同一批处理连续执行生成的 hook 两次，PATH 只有一个 shims 首项，实际 `java -version` 为 11。日志：`output/verification/cmd-hook-check.log`。
4. 当前工具执行环境访问 HKCU CMD 启动项被拒绝；没有写入或伪称已安装永久接入。上述 `-Install` 必须从允许操作用户注册表的常规 PowerShell 执行。
5. 完整工程复验日志为 `output/verification/20261201-033154-221/`：Rust 47 项中 45 通过，原有 HKCU / Junction 两项仍受权限限制；6 项 Node 测试、格式、check、Clippy、前端与桌面构建、Shim 资源检查通过。
6. Windows CI 加入相同真实持续 CMD 的双 JVM 切换验收。远程工作流尚未触发，原生 GUI 点击及桌面终端窗口仍需宿主机验证。

官方机制参考：[CMD AutoRun 与 /D](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd)、[进程环境变量继承](https://learn.microsoft.com/en-us/windows/win32/procthread/environment-variables)。
