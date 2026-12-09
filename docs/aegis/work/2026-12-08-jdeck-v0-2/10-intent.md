# JDeck v0.2.0 实施意图

## 目标与范围
按 `plan/V0_2_PLAN.md` 顺序完成 M6、M7、M8，交付通过校验的 Windows x64 v0.2.0 便携 ZIP、NSIS 与 MSI。

## 基线与权限
- 权威依据：`plan/V0_2_PLAN.md`、`plan/JDeck_Plan.md`、`plan/PROGRESS.md` 均已完整读取。
- 起点：`master@29b424c9023a6633e1f1246d2a3b7b601a77e6a9`，与 `origin/master` 为 0/0。
- 预存状态：仅 `plan/V0_2_PLAN.md` 未跟踪，保留不改；无活动 Git 操作；单工作区。
- TDD：Mode off / Decision skipped；执行指定验证，不加载严格 TDD。

## 执行锁
- Cargo 全程 `--offline --locked`；不引入新 crate/npm 包。
- `schema_version=1`，配置新增字段使用 serde 默认值；不修改、放宽或忽略现有测试。
- `jdeck-shim` 保持关闭 manager 的轻依赖。
- 外部文件改前备份、原子替换、compare-before-restore；测试只用隔离目录/注册表键。
- 不做 Git commit/push，不做 macOS 原生构建声明，不将编译或单测等同于完整 UI 人工验收。

## Change Necessity
- 用户可见需要：项目绑定、PowerShell 接入、Maven 管理、CLI 与 v0.2.0 发布均为明确新增功能。
- 无代码选项：现有 v0.1.0 不具备这些用户结果。
- 决策：code-change；最小边界为计划指定的新核心 owner 文件、IPC/UI 接线、CLI crate、脚本与文档。
- ArchitectureReviewRequired：false；沿用已批准的双进程/core 复用架构，无替代架构或外部依赖决策。

## 完成证据
每里程碑指定 Rust/前端门禁退出 0；真实 Shim 多目录与 PowerShell 隔离验证；CLI 隔离全命令退出 0；最终三类发布产物、verify-bundle 与 SHA-256。停止状态：done、blocked、needs-verification、scope-exceeded。
