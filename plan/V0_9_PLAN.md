# JDeck v0.9.0 迭代规划与技术设计文档

> **版本目标**：`0.9.0`（Pre-1.0 Polish：Doctor 100% 真双语化 + CLI 自动补全与 JDK 安全卸载 + 进程雷达 JDK 筛选 + `v1.0.0` 就绪度清单）  
> **前置基线**：`v0.8.0`（commit `ed2a7d9`）已完成核心 Doctor 双语化、项目卡片 `.jdeck.json` 工具徽章、`jdeck-cli env` / `doctor --json` / `status --disk` 与官网兜底版本对齐。  
> **核心升级定位**：清偿 `doctor.rs` 剩余全部中文详情残留，补齐 CLI `completions` 与 `jdk rm` 安全预览卸载，优化进程雷达筛选体验，并建立 `v1.0.0` 正式版验收清单。

---

## 一、全局工程约束

1. **零未缓存外部依赖（离线锁死）**：保持 `cargo ... --offline --locked` 通过，不引入任何未缓存的外部 crate 或 npm 包。
2. **向后兼容 `v0.1.0`–`v0.8.0` 配置**：`config.json` 保持 `schema_version = 1`。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts` 100% Key 对齐。
4. **安全底线**：`jdeck-cli jdk rm` 默认只读预览（`dry_run=true`），删除须显式传 `--yes`；`completions` 仅输出静态脚本到 stdout。

---

## 二、里程碑详细设计（M27 → M29）

### M27 · Doctor 100% 全量双语收尾
- 为 `crates/jdeck-core/src/doctor.rs` 中剩余检查项（`user-path` Windows/Unix、`shell-java-home`、`java-javac`、`multiple-java`、`current`、`download-tools`、`oracle-javapath`）补齐 `detail_key` + `params`。
- 同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，实现英文界面下 Doctor 页面 0 中文残留。

### M28 · CLI 自动补全、JDK 删除与进程雷达增强
1. `jdeck-cli completions <bash|zsh|pwsh>`：零依赖输出覆盖全部子命令的 Shell 补全脚本。
2. `jdeck-cli jdk rm <id> [--yes]`：复用 `management::remove_jdk`；默认只读预览，删除须显式传入 `--yes`。
3. `src/pages/Processes.tsx`：新增按命中 JDK 主版本快捷过滤标签（全部 / 各已发现主版本）。

### M29 · `v1.0.0` 就绪度清单与版本收尾
- 新增 `plan/V1_0_CHECKLIST.md`。
- 全仓版本统一升至 `0.9.0`，同步更新 `CHANGELOG.md`、`README.md`、`README_EN.md` 与 `website/src/lib/github.ts`。
- 通过全部离线 Rust 与前端门禁。

---

## 三、明确不纳入 `v0.9.0` 的内容

- 不做静默无签名自动更新；
- 不做项目 `pom.xml` / `build.gradle` 的侵入式自动改写；
- 不做常驻后台守护进程；
- 不改变 `config.json` 的 `schema_version = 1`；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
