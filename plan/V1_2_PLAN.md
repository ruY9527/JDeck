# JDeck v1.2.0 深度迭代规划与技术设计文档

> **版本目标**：`1.2.0`（`.sdkmanrc` 三件套全对称 + Projects Wrapper 精确联动与漂移感知 + Installed 导出面板重构 + 只读镜像测速 + `jdeck-cli doctor --strict`）  
> **前置基线**：`v1.1.0`（commit `1c1d0e5`）已完成 `src-tauri` 14 条 `unused_imports` 清零、Wrapper 精确版本解析、`.sdkmanrc`（`java=`）只读兜底与 `toolchains.xml` / IDEA 片段导出。  
> **核心定位**：补齐 `.sdkmanrc` 与 Wrapper 的最后一公里闭环，收拢已安装页拥挤的导出按钮为清爽的预览折叠面板，提供零后台轮询的镜像源测速与 CI 严格体检门禁。

---

## 一、全局工程约束

1. **遵循 `1.x` 兼容承诺**：`config.json` 保持 `schema_version = 1`；所有新增字段带 `#[serde(default)]`。
2. **零未缓存外部依赖（离线锁死）**：保持 `cargo ... --offline --locked` 通过，不引入未缓存的外部 crate 或 npm 包。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `JAVA_TOOLS` 保持 13 项、`SHIM_TOOLS` 保持 15 项不变；
   - `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts` 100% Key 对齐。
4. **安全底线**：绝不自动修改用户的镜像配置、`.sdkmanrc`、`pom.xml` 或 `build.gradle`；镜像测速仅由用户手动触发、强制 HTTPS、短超时、无后台定时器。

---

## 二、里程碑详细设计（M36 → M38）

### M36 · 全链路工具链对称闭环
1. **`.sdkmanrc` 三件套全对称（`crates/jdeck-core/src/selection.rs`）**
   - 在 `resolve_maven` / `resolve_gradle` 中补齐 `.sdkmanrc` 只读兜底（读取 `maven=`、`gradle=`），与 `resolve()` 完全一致；严禁改写用户文件。
   - 新增单元测试覆盖优先级：`.jdeck.json` > `.sdkmanrc` > 项目绑定 > 全局激活，以及缺失版本显式报错。
2. **Projects 页 Wrapper 精确联动与漂移提示（`src/pages/Projects.tsx`）**
   - 消费 `wrapper_maven_version` / `wrapper_gradle_version`：
     - 若本机已安装匹配版本且当前绑定不一致，提供 **「对齐 Wrapper」** 按钮；
     - 若本机未安装匹配版本，展示缺失提示徽章。
   - 若 `.jdeck.json` 声明的 `declared_maven` / `declared_gradle` 与本地绑定不一致，展示轻量漂移提示徽章。

### M37 · 导出体验重构与只读镜像源测速
1. **Installed 页「IDE 与工具链导出」收纳重构（`src/pages/Installed.tsx`）**
   - 英雄卡片主操作区精简为：**复制 `JAVA_HOME`**、**验证 Java**、**IDE / 工具链导出（折叠面板）**。
   - 展开面板内提供统一预览与一键复制：VS Code `java.configuration.runtimes` JSON、Gradle `org.gradle.java.home`、Shell `export`（`sh` / `pwsh` / `cmd` 切换）、Maven `toolchains.xml`、IntelliJ IDEA `misc.xml` 语言级别片段。
2. **只读镜像源延迟测速（`crates/jdeck-core/src/mirror_probe.rs`）**
   - 仅在 `downloads` feature 下编译（保持 `jdeck-core --no-default-features` 极简）。
   - 复用系统 `curl`（强制 HTTPS、`--max-time 4`、只读请求），探测官方 / 阿里云 / 腾讯云 / 华为云并按 RTT 排序返回。
   - CLI 新增 `jdeck-cli mirror bench`；前端 Maven / Gradle 面板增加「测速」按钮，仅展示延迟与推荐预设，不自动切换镜像。

### M38 · CI 严格门禁与发布收尾
1. **`jdeck-cli doctor --strict`**（支持 `--json --strict` 组合）：存在 `Error`（或 `--strict` 下的 `Warning`）时返回退出码 `1`。
2. 全仓版本统一升至 `1.2.0`（含 `website/src/lib/github.ts`、`CHANGELOG.md`、`README.md`、`README_EN.md`）。
3. 通过全部离线 Rust 与前端验证门禁。

---

## 三、明确不纳入 `v1.2.0` 的内容

- 保持 `config.json` `schema_version = 1` 不变；
- 不做无签名静默自动更新（保留 `plan/RELEASE_SIGNING.md` 独立轨）；
- 不做后台定时测速或常驻守护进程；
- 不自动修改用户构建文件或镜像配置；
- 不引入未缓存的第三方 Rust crate 或 npm 依赖。
