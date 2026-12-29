# JDeck v1.1.0 迭代规划与技术设计文档

> **版本目标**：`1.1.0`（Wrapper 精确版本解析 + `.sdkmanrc` 只读兼容 + Maven Toolchains / IDEA 片段导出 + `src-tauri` 警告清零）  
> **前置基线**：`v1.0.0` GA（commit `36c8d85` / tag `v1.0.0`）已冻结 `1.x` 配置、`.jdeck.json`、脱敏快照与 CLI 契约。  
> **核心定位**：提升真实多工具团队的迁移与开箱体验，同时清零 `v1.0.0` Release 打包期间暴露的 14 条 `src-tauri/src/commands/*.rs` `unused_imports` 警告。

---

## 一、全局工程约束

1. **遵循 `1.x` 兼容承诺**：`config.json` 保持 `schema_version = 1`；所有新增字段带 `#[serde(default)]`。
2. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 通过，不引入未缓存的外部 crate 或 npm 包。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts` 100% Key 对齐。
4. **安全底线**：绝不改写用户的 `.sdkmanrc`、`pom.xml` 或 `build.gradle`。

---

## 二、里程碑详细设计（M33 → M35）

### M33 · `src-tauri` 警告清零与 Wrapper 精确版本解析
1. **清理 `src-tauri/src/commands/*.rs` 全部 `unused_imports` 警告**
   - 按各子模块实际引用精简 `use` 导入，达成 `jdeck` 零编译警告。
2. **Wrapper 版本精确识别（`crates/jdeck-core/src/projects.rs`）**
   - `ProjectInspection` 新增 `#[serde(default)] pub wrapper_maven_version: Option<String>` 与 `#[serde(default)] pub wrapper_gradle_version: Option<String>`。
   - 前端 `Projects.tsx` 同步展示精确 Wrapper 版本号并在本机未安装时引导前往构建工具页。

### M34 · `.sdkmanrc` 只读兼容与 IDE 工具链片段导出
1. **`.sdkmanrc` 只读兼容（`crates/jdeck-core/src/selection.rs`）**
   - 在同级目录未发现 `.java-version` / `.jdeck.json` 时，以只读低优先级方式解析 `.sdkmanrc` 中的 `java=`、`maven=`、`gradle=` 键（支持 `#` 注释与空行，支持 `21.0.2-tem` 风格版本号提取主/精确版本）。
   - 新增单元测试覆盖优先级与解析边界。
2. **IDE / 构建工具链片段导出（`src/pages/Installed.tsx`）**
   - 一键复制 **Maven `toolchains.xml`**（汇总本机全部已登记 JDK 生成标准 `<toolchains>` XML）与 **IntelliJ IDEA `misc.xml` 语言级别参考片段**。
   - 同步补齐双语词条。

### M35 · 文档、版本与门禁收尾
- 全仓版本统一升至 `1.1.0`（含 `website/src/lib/github.ts`、`CHANGELOG.md`、`README.md`、`README_EN.md`）。
- 跑通全部离线 Rust 与前端验证门禁。

---

## 三、明确不纳入 `v1.1.0` 的内容

- 不改变 `config.json` 的 `schema_version = 1`；
- 不做无签名静默自动更新；
- 不侵入式改写用户的 `pom.xml`、`build.gradle` 或 `.sdkmanrc`；
- 不引入常驻后台守护进程；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
