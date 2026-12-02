# Windows 新开普通 CMD 切换 JDK 不生效的根因分析与彻底解决方案

> **现象**：在 JDeck 界面中将 JDK 从 `Java 21` 切换为 `Java 11.0.16.1`（界面显示“使用中”），随后按常规方式新开一个普通 CMD 窗口执行 `java -version`，仍然输出 `21`（或未命中 JDeck 的 Java 11）。  
> **检查日期**：2026-12-01

---

## 一、实机取证与根因分析

通过直接检查本机 Windows 注册表环境变量、`where.exe java`、CMD AutoRun 以及 JDeck 源码（`shims.rs`、`environment/windows.rs`、`terminal.rs`、`TerminalConnection.tsx`），确认这是 **三层原因叠加** 导致的，而非 Shim 本身失效：

### 根因 1（最核心）：Windows 系统级 `Machine PATH` 硬编码抢占了所有普通终端
实机检查本机环境变量结果如下：
- **Machine `PATH`（系统级 `HKLM`）**：最开头就硬编码了 `D:\software_env\jdk21\bin`（且重复出现两次，外加 `D:\software_env\jdk21\jre\bin`）：
  ```text
  D:\software_env\jdk21\bin;...;D:\software_env\jdk21\bin;D:\software_env\jdk21\jre\bin;...
  ```
- **Machine `JAVA_HOME`（系统级 `HKLM`）**：硬编码为 `D:\software_env\jdk21`。
- **User `PATH`（用户级 `HKCU`）**：当前不含任何 JDeck `shims` 路径。
- **`HKCU\Software\Microsoft\Command Processor\AutoRun`**：当前为空。
- **`where.exe java`**：直接命中 `D:\software_env\jdk21\bin\java.exe`。

**Windows 底层铁律**：  
每当系统启动一个普通 CMD / PowerShell 进程时，Windows 构造进程最终 `PATH` 的合并顺序永远是：
```text
最终进程 PATH = [系统级 Machine PATH (HKLM)] + ";" + [用户级 User PATH (HKCU)]
```
因此：**只要系统级 `Machine PATH` 中存在硬编码的 `D:\software_env\jdk21\bin`，即便 JDeck 把 `shims` 写到用户级 `User PATH` 的最前方，新开的普通 CMD 依然永远先命中 `Machine PATH` 里的 JDK 21，根本轮不到 JDeck 的 Shim。**

### 根因 2（产品交互断点）：CMD 永久自动接入仅停留在外部脚本，未集成到 GUI
- 当前 JDeck 仓库虽然存在 `scripts/setup-cmd-integration.ps1`（用于将 `jdeck-cmd-init.cmd` 写入 `HKCU\Software\Microsoft\Command Processor\AutoRun`，使每个新开的普通 CMD 在启动时把 JDeck `shims` 放到进程 `PATH` 最前方，从而越过 `Machine PATH` 抢占），但：
  1. 它**没有内置到 Rust 后端 (`jdeck-core`) 与前端 GUI** 中，用户在界面里点击「启用」时不会生效，且只能看到「打开 Java CMD」和「复制已有 CMD 接入命令」两个临时入口；
  2. 此前文档指引的脚本参数指向的是测试临时目录（`output/desktop-validation-20261201/profile`），并非用户实际运行 JDeck 时使用的 `JDECK_HOME`。

### 根因 3（状态感知与多终端覆盖不足）
- 在 `crates/jdeck-core/src/shims.rs::activate_for_desktop` 中，仅在 `sync_system_java_home == true` 时才会尝试调用 `environment::install_locked`；用户首次切换版本时，界面顶部卡片显示“Java 11.0.16.1 已选择 / 使用中”，容易让用户误以为系统普通 CMD 已经可以直接切换。
- 除 CMD 外，如果用户新开 **PowerShell**、**Git Bash** 或在 **VS Code 集成终端** 中运行 `java -version`，同样会被系统级 `Machine PATH` 中的 `D:\software_env\jdk21\bin` 抢占。

---

## 二、彻底解决方案（分层设计，兼顾“免提权可用”与“全终端根治”）

要让用户在 JDeck 切换版本后，**随便新开一个普通 CMD 就能立刻生效**，需要从底层与 GUI 同时补齐以下 4 项改造：

### 方案 1（核心必做，免管理员权限）：将 CMD AutoRun 永久接入原生集成进 Rust 与 GUI
1. **在 `crates/jdeck-core` 中新增原生 Windows CMD 接入模块（例如 `crates/jdeck-core/src/terminal/cmd_autorun.rs`）**：
   - 使用已缓存的 `winreg` 直接操作 `HKCU\Software\Microsoft\Command Processor\AutoRun`（用户级注册表，**无需管理员权限**）。
   - 生成并校验托管脚本 `<JDECK_HOME>/jdeck-cmd-init.cmd`（动态使用当前运行的 `store.home()`，避免写死测试路径）：
     ```bat
     @rem Managed by JDeck - CMD PATH only
     @if not exist "%~dp0shims\java.exe" exit /b 0
     @if /I "%PATH:~0,<N>%"=="%~dp0shims;" exit /b 0
     @set "PATH=%~dp0shims;%PATH%"
     ```
     *(注：通过批处理动态计算或安全子串检测防止重复前置；如路径含非 ASCII 字符需妥善处理编码/短路径或给出明确提示)*。
   - **安全与幂等保障**：
     - 安装前备份原有 `AutoRun` 的值与类型（`REG_SZ` / `REG_EXPAND_SZ`）到 `<JDECK_HOME>/backups/` 与 `cmd-integration-receipt.json`；
     - 若已有其他程序的 `AutoRun`，采用 `<原命令> & if exist "..." call "..."` 追加，绝不覆盖；
     - 重复安装幂等，不产生重复条目；
     - 卸载/恢复时执行 `compare-before-restore`，若外部程序修改了 `AutoRun` 则拒绝覆盖。
2. **新增 Tauri Commands 与前端状态展示**：
   - `TerminalStatus` 新增字段：
     - `machine_path_conflicts: Vec<String>`（精准列出 `HKLM` 系统级 PATH 中抢占 Java 的目录，如 `D:\software_env\jdk21\bin`）
     - `user_path_has_shims: bool`
     - `cmd_autorun_installed: bool`（是否已为当前 `JDECK_HOME` 接入永久 CMD AutoRun）
     - `cmd_autorun_other_profile: Option<String>`（是否指向了旧的/其他 JDeck 配置目录）
   - 新增 Tauri Commands：
     - `install_cmd_autorun`：一键部署 shims + 写入 `HKCU` CMD AutoRun，立即返回最新 `TerminalStatus`；
     - `remove_cmd_autorun`：一键安全卸载并恢复原 `AutoRun`。
3. **升级 `Installed` 页面的「终端接入」卡片 (`TerminalConnection.tsx`)**：
   - 当检测到 `machine_path_conflicts` 非空且 `!cmd_autorun_installed` 时，用醒目的警告样式直接说明原因：
     > 检测到系统环境变量（Machine PATH）中硬编码了 `D:\software_env\jdk21\bin`，它会抢占新开普通 CMD 的默认 Java。
   - 提供明确的一键按钮：**「一键接入所有普通 CMD（免管理员）」**（安装后切换为「已接入普通 CMD · 点击卸载」）。
   - 接入成功后明确提示：**“已生效：现在新开任意普通 CMD 执行 `where java` 与 `java -version`，都会自动跟随 JDeck 实时切换。”**

### 方案 2（全终端彻底根治，支持 CMD + PowerShell + IDE）：Doctor 增加系统级 `Machine PATH` 抢占的一键提权修复
- 仅靠 CMD AutoRun 能解决所有普通 CMD，但不能解决普通 PowerShell / Git Bash / 其他直接继承系统 `PATH` 的进程被 `HKLM` 抢占的问题。
- 在 **Doctor（环境体检）** 中针对 `machine_path_conflicts`（系统级 PATH 中硬编码的 JDK `bin` / `jre\bin`）：
  1. 准确列出所有冲突项（例如本机的两条 `D:\software_env\jdk21\bin` 与 `D:\software_env\jdk21\jre\bin`）；
  2. 提供 **「管理员权限清理系统 PATH 冲突（自动备份）」** 选项（通过 Windows UAC `ShellExecuteW("runas", ...)` 启动单次提权辅助流程，先将完整 `HKLM` 原值备份到 `<JDECK_HOME>/backups/machine-env-*.json`，再移除冲突的硬编码 JDK 路径并广播 `WM_SETTINGCHANGE`，同时确保用户级 `HKCU\Environment\Path` 最前方为 `JDeck shims`）；
  3. 同步保留详细的手动修改指引（系统环境变量 → 编辑系统 `Path` → 删除 `D:\software_env\jdk21\bin`），方便不愿提权的用户自行处理。

### 方案 3（体验防坑）：便携包与正式安装目录的路径一致性提示
- 当 `cmd_autorun_other_profile` 检测到 `AutoRun` 指向另一个目录（例如旧的 `output/portable/...` 或 `output/desktop-validation-...`）时，在界面明确提示并提供「一键更新为当前 JDeck 目录」按钮，避免用户删掉旧目录或切换安装方式后 CMD 接入失效。

---

## 三、验收标准（修完后必须全部满足）

1. **自动化测试**：
   - `crates/jdeck-core` 新增 CMD AutoRun 单元测试与隔离注册表键集成测试（覆盖：全新安装、追加已有 `AutoRun`、幂等重复安装、切换 Profile 提示、`compare-before-restore` 卸载恢复、恶意/特殊字符路径拒绝）。
   - 全工作区 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets --offline --locked -- -D warnings`、`cargo test --workspace --offline --locked`、`npm run typecheck`、`npm run test`、`npm run build` 全部通过（退出码 0）。
2. **真实本机普通 CMD 闭环验收**：
   - 启动 JDeck，在界面点击 **「一键接入所有普通 CMD」**；
   - 在 JDeck 中选择 **Java 11.0.16.1**；
   - 按 `Win + R` 输入 `cmd` 打开一个**全新的普通 CMD 窗口**（不通过 JDeck 按钮启动，不手动 `set PATH`）：
     - 执行 `where java`：首项必须是 `<当前 JDECK_HOME>\shims\java.exe`；
     - 执行 `java -version`：必须输出 `11.0.16.1`；
   - **不关闭该 CMD 窗口**，回到 JDeck 切换为 **Java 21**，再在该 CMD 窗口直接执行 `java -version`：必须立即输出 `21`；
   - 再切回 **Java 11.0.16.1**，执行 `java -version`：必须立即输出 `11.0.16.1`；
   - 点击「卸载普通 CMD 接入」后，确认 `HKCU\Software\Microsoft\Command Processor\AutoRun` 恢复为安装前的精确状态。
