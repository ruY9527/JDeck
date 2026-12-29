# JDeck v1.3.0 迭代规划与技术设计文档

> **版本目标**：`1.3.0`（镜像测速桌面端 UI 闭环 + 进程雷达按内存排序 + Projects 一键按 `.jdeck.json` 对齐 + 文档进度对齐）  
> **前置基线**：`v1.2.0`（commit `348f048`）已完成 `.sdkmanrc` 三件套全对称、Projects Wrapper 精确联动与漂移提示、Installed 折叠式导出预览面板、`mirror_probe.rs`（`jdeck-cli mirror bench` + `bench_mirrors`）与 `jdeck-cli doctor --strict`。  
> **核心定位**：将 `v1.2.0` 已就绪的 `bench_mirrors` 能力接到桌面端 Maven / Gradle 面板，补齐排查高内存进程的排序能力与 `.jdeck.json` 一键对齐按钮，并更新 `plan/PROGRESS.md` 索引。

---

## 一、全局工程约束

1. **遵循 `1.x` 兼容承诺**：`config.json` 保持 `schema_version = 1`。
2. **零未缓存外部依赖（离线锁死）**：全程保持 `cargo ... --offline --locked` 通过，不引入未缓存的外部 crate 或 npm 包。
3. **保护极简 `jdeck-shim` 与双语完整性**：
   - `cargo check -p jdeck-core --no-default-features --offline` 持续通过；
   - `src/i18n/zh-CN.ts` 与 `src/i18n/en-US.ts` 100% Key 对齐。
4. **安全底线**：镜像测速仅由用户手动点击触发（零后台定时器），且仅展示推荐结果、不自动改写镜像配置。

---

## 二、里程碑详细设计（M39 → M41）

### M39 · 镜像测速桌面端 UI 闭环
- 新增可复用组件 `src/components/MirrorBenchmark.tsx`：点击「镜像测速」调用 `api.benchMirrors()`，按 RTT 从快到慢展示官方 / 阿里云 / 腾讯云 / 华为云延迟与可达状态，提供显式「应用此源」回调按钮。
- 接入 `src/pages/Maven.tsx` 与 `src/pages/Gradle.tsx`。

### M40 · 进程雷达内存排序 & Projects 对齐 `.jdeck.json`
- `src/pages/Processes.tsx`：新增排序切换（`默认` / `按内存降序`）。
- `src/pages/Projects.tsx`：当 `.jdeck.json` 的 `declared_maven` / `declared_gradle` 在本机已安装且与当前绑定不一致时，提供 **「按 `.jdeck.json` 对齐」** 按钮。

### M41 · 文档对齐与版本收尾
- 更新 `plan/PROGRESS.md` 补齐 `v0.5.0`–`v1.3.0` 版本索引。
- 全仓版本统一升至 `1.3.0`（含 `website/src/lib/github.ts`、`CHANGELOG.md`、`README.md`、`README_EN.md`）。
- 跑通全部离线 Rust 与前端验证门禁。
