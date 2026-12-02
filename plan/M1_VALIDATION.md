# M1 验证说明

设计依据仅为 [JDeck_Plan.md](./JDeck_Plan.md)；本文件提供执行方法与验收证据入口。

## 准备依赖并执行阶段门禁

在 JDeck 根目录的 PowerShell 中执行：

```powershell
.\scripts\verify-m1.ps1 -InstallDependencies
```

依赖已经安装且 Cargo 缓存完整后，直接离线验收：

```powershell
.\scripts\verify-m1.ps1 -Offline
```

该入口不执行网络预检、不安装依赖，依次运行格式、Cargo check、Cargo test、实机扫描、前端类型检查与前端构建。Cargo 命令显式附加 `--offline`。如果依赖尚未安装，才使用 `-InstallDependencies`。

当前项目使用官方 npm registry 与官方 crates.io。按用户最新选择，执行时可统一走本地 HTTP/Mixed 代理端口 7897：

```powershell
.\scripts\verify-m1.ps1 -InstallDependencies -Proxy http://127.0.0.1:7897
```

`-Proxy` 只在脚本执行期间设置 npm、Cargo 及通用 HTTP 代理变量，结束时恢复原值。不会写入系统代理或把本机代理端口固化为所有用户的默认配置。TLS 和包完整性校验保持启用。此参数与 `-Offline` 互斥。

网络诊断仅作为可单独运行的辅助工具，不作为验收脚本的强制门禁。已安装的依赖不会因为网络预检失败而无法验收；代理/直连安装也直接尝试实际包管理命令。

可独立检查官方源和镜像连通性：

```powershell
node scripts/diagnose-network.mjs
```

诊断会输出实际 HTTP 状态或底层错误码，并保存到 `output/verification/network-diagnostics.json`。当官方源与所有镜像均出现 `ENOTFOUND` 时，换源不能解决当前执行环境的域名解析问题。

启用代理运行诊断时，记录独立保存在 `output/verification/network-diagnostics-proxy.json`，避免与直连结果混淆。若当前执行环境拒绝访问 `127.0.0.1:7897` 并报套接字权限错误，需要可访问该代理的执行环境；不能据此判断宿主机的代理程序没有运行。

## Rust 工具链预检

验收脚本会先检查工具版本、`rustup show` 与 Rust 格式，再安装依赖。若系统 `rustup.exe` 崩溃，但现有 Cargo/Rust 代理是内容一致的有效 rustup 代理，`scripts/resolve-rustup.ps1` 会在 `output/toolchain/` 生成并验证本地入口。该入口仅复用已经安装的工具链，不覆盖用户目录中的程序。

```powershell
$rustupExecutable = .\scripts\resolve-rustup.ps1
& $rustupExecutable show
```

脚本遇到第一个非零退出码立即停止，并将各命令输出的末尾和退出码追加到 `plan/PROGRESS.md`。完整日志保留在 `output/verification/`。

等价的主要手动命令：

```powershell
npm install
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace
cargo run -p jdeck-core --example scan
npm run typecheck
npm run build
npm run tauri -- --version
npm run tauri dev
```

第一次成功安装后应保留并提交生成的 `package-lock.json` 和 `Cargo.lock`。尚未成功解析依赖时不手工伪造锁文件。

## 实机扫描比对

只读扫描 example 不修改 `~/.jdeck`。将输出中的版本、厂商、架构、绝对路径与真实 JDK 的 `release` 文件逐项核对；扫描到更多 JDK 时也需核对来源。Windows 基准见 `PROGRESS.md`。

桌面应用启动后：

1. 自动扫描结果与只读 example 一致。
2. 导入相同目录以及 `.jdk` Bundle 不产生重复条目。
3. 输入不存在的目录或纯 JRE 目录时展示真实错误。
4. 重启应用后已导入目录仍在，配置损坏时明确失败，不覆盖原文件。
5. JDK 9 及以上如果缺少 `lib/modules`，扫描给出残缺安装提示、导入失败；不能仅凭 `release` 文件认定该安装可用。

## 当前边界

M1 仅实现扫描与配置。Shim 转发、系统 PATH/JAVA_HOME 修改、托盘切换、商店下载、Doctor、安装包发布分别属于后续里程碑；M1 全部验证通过前不推进这些功能。当前扫描与测试均不修改用户级系统环境变量。

平台模块静态隔离不等同于 macOS 编译验证。macOS 的真实编译与运行结果必须来自安装 Apple SDK 的 macOS 主机，不能用当前 Windows 主机结果替代。

参考 API：[Tauri v2](https://v2.tauri.app/develop/calling-rust/)、[shadcn/ui Vite 安装](https://ui.shadcn.com/docs/installation/vite)。
