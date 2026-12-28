# JDeck v0.8.0 迭代规划与技术设计文档

> **版本目标**：`0.8.0`（Doctor 100% 真双语化 + `.jdeck.json` 差异感知 + `jdeck-cli env` / `doctor --json` / `status --disk` + 官网兜底对齐）  
> **前置基线**：`v0.7.0`（commit `0970e89`）已完成桌面端 Unix Shell 接入 UI、项目页导出 `.jdeck.json`、Doctor 项目配置校验、CLI `status` / `jdk import` 以及 `README` 对齐。  
> **核心升级定位**：清偿 `doctor.rs` 英文界面仍显示中文的最后一块国际化债务，补齐 CI/SSH 场景开箱即用的 `jdeck-cli env` 与机器可读 `doctor --json`，让项目卡片直接感知 `.jdeck.json` 中声明的 Maven / Gradle 版本，并将官网版本兜底同步至 `0.8.0`。

---

## 一、全局工程约束

1. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 通过，不引入未缓存的外部 crate 或 npm 包。
2. **向后兼容 `v0.1.0`–`v0.7.0` 配置**：`config.json` 保持 `schema_version = 1`；所有新增结构体字段均带 `#[serde(default)]`。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - 所有新增 UI / Doctor 文案同步补齐 `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts`，保证 `tests/i18n.test.mjs` 100% Key 对齐。
4. **安全底线与测试隔离**：`jdeck-cli env` 与 `doctor --json` 严格只读，绝不修改任何用户配置文件。

---

## 二、里程碑详细设计（M24 → M26）

### M24 · Doctor 100% 双语化与 `.jdeck.json` 差异感知

1. **Doctor 结构化双语输出（`crates/jdeck-core/src/doctor.rs`）**
   - 为 `shims`、`user-path`、`process-path`、`java-javac`、`multiple-java`、`current`、`download-tools`、`mvn-shim`、`gradle-shim`、`project-jdeck-json` 等核心体检项补齐 `title_key`、`detail_key` 与 `params`。
   - 保留原有 `title` / `detail` 字段兼容 CLI 文本输出。
   - `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts` 同步补齐全部 `doctor.check.*` 词条。
2. **项目卡片感知 `.jdeck.json` 工具链（`crates/jdeck-core/src/projects.rs` + `src/pages/Projects.tsx`）**
   - `ProjectInspection` 新增 `#[serde(default)] pub declared_maven: Option<String>` 与 `#[serde(default)] pub declared_gradle: Option<String>`。
   - 在 `Projects.tsx` 项目卡片上展示声明的 Maven / Gradle 版本，便于团队核对与本地绑定的一致性。

---

### M25 · CLI 自动化增强（`env`、`doctor --json`、`status --disk`）

1. **`jdeck-cli env [--shell sh|pwsh|cmd]`**
   - 只读解析当前目录生效的 JDK / Maven / Gradle，按指定 Shell 输出可直接 `eval` / `Invoke-Expression` 的环境变量语句（`JAVA_HOME`、`M2_HOME`、`MAVEN_HOME`、`GRADLE_HOME` 与前置 `shims` 的 `PATH`）。
2. **`jdeck-cli doctor --json`**
   - 将 `doctor::Report` 以格式化 JSON 输出到 stdout，便于 CI 与脚本断言。
3. **`jdeck-cli status --disk`**
   - 在原有状态摘要基础上追加托管 JDK / Maven / Gradle 总体积与 Maven 残留文件 / Gradle 缓存体积统计（只读）。

---

### M26 · 官网对齐、代码整洁化与版本收尾

1. **同步官网与全仓版本**
   - 更新 `website/src/lib/github.ts` 的 `FALLBACK_VERSION` 与全仓版本号至 `0.8.0`；更新 `CHANGELOG.md`、`README.md`、`README_EN.md`。
2. **离线验证门禁**
   - Rust：`cargo fmt --check`、`cargo check -p jdeck-core --no-default-features --offline`、`cargo clippy -p jdeck-core -p jdeck-shim -p jdeck-cli --offline -- -D warnings`。
   - 前端：`npm run typecheck`、`npm test`、`npm run build`、`npm run web:build`。

---

## 三、明确不纳入 `v0.8.0` 的内容

- 不做静默无签名自动更新；
- 不做项目 `pom.xml` / `build.gradle` 的侵入式自动改写；
- 不做常驻后台守护进程；
- 不改变 `config.json` 的 `schema_version = 1`；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
