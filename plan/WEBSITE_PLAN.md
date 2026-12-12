# JDeck 官方网站设计与 GitHub Pages 发布方案

> **线上发布地址**：`https://ruy9527.github.io/JDeck/`  
> **关联仓库**：`https://github.com/ruY9527/JDeck`  
> **目标定位**：打造一款兼具 **Linear / Raycast / OrbStack 极客美学** 与 **可交互式产品体验** 的高颜值开源项目官网，支持中英双语、暗/亮主题、实时 GitHub Release 拉取，并通过 GitHub Actions 全自动部署到 GitHub Pages。

---

## 一、视觉美学与“炫酷感”核心设计

### 1.1 整体风格定位：Developer-First Dark Aesthetic
- **默认深空暗黑主题（支持右上角一键切浅色）**：
  - 主背景：`#060913`（深邃午夜蓝黑），叠加极细微的科技网格点阵（Radial Dot Grid）与顶部柔和的星云径向光晕（Indigo `#6366F1` + Cyan `#22D3EE` + Java 咖啡琥珀光 `#F59E0B`）。
  - 卡片质感：半透明玻璃拟态（`rgba(15, 23, 42, 0.55)` + `backdrop-blur-xl`）+ `1px` 极细边框（`rgba(255, 255, 255, 0.08)`）。
  - **鼠标跟随聚光灯（Spotlight Border & Glow）**：Bento 卡片在鼠标划过时，边缘与表面呈现柔和的径向聚光追踪效果（纯 CSS 变量 + 轻量 `onMouseMove`，60fps 流畅无卡顿）。
- **字体与排版**：
  - 标题大字重紧凑字距（`tracking-tight`），关键数据与命令区采用等宽字体栈（`JetBrains Mono / Cascadia Code / ui-monospace`），数字使用 `tabular-nums`。
- **动效克制而高级**：
  - 全部使用 GPU 加速的 CSS Transform / Opacity（进入视口淡入上浮、光束流动动画、终端打字机光标、版本号平滑切换），并尊重系统 `prefers-reduced-motion`。

---

## 二、页面信息架构与 7 大核心板块

### 板块 1：悬浮毛玻璃导航栏（Sticky Glass Navbar）
- **左侧**：`JDeck.` 品牌图标与渐变点缀 + 版本号胶囊（动态显示最新 Release，如 `v0.3.0`）。
- **中间**：锚点导航（`特性 Features` / `交互演示 Demo` / `架构原理 Architecture` / `下载 Download`）。
- **右侧**：
  - **中 / EN 双语一键切换**（默认自动识别浏览器语言，持久化到 `localStorage`）；
  - **暗黑 / 浅色主题切换**；
  - **GitHub 按钮**（实时拉取并展示仓库 Star 数，离线/限流时优雅降级不显示数字）。

### 板块 2：Hero 首屏 + 「可交互模拟桌面端与终端联动台」（核心亮点）
- **上半区（居中视觉焦点）**：
  - 动态流光标签：`✨ v0.3.0 Published · Windows & macOS · Rust + Tauri v2`
  - 超大渐变主标题：
    - 中文：**现代化的 Java 环境可视化控制台**
    - 英文：**The Modern Visual Control Deck for Java.**
  - 副标题：一句话讲清核心价值——原生 Rust Shim 毫秒级热切换、无需重启终端、项目级自动隔离、一键下载 OpenJDK 与管理 Maven/Gradle 镜像。
  - **智能 OS 识别主 CTA 按钮**：
    - 自动识别访客平台（Windows / macOS），主按钮直接显示「下载 Windows 安装包 (v0.3.0)」或「下载 macOS 版本 (v0.3.0)」，直链 GitHub Releases；
    - 次按钮：「查看 GitHub 源码」+ 「在线体验切换 ↓」。
  - 底部精简信任指标条：`~6 MB 极致轻量` · `<1ms Shim 转发` · `118+ 自动化测试` · `MIT 开源免费`。
- **下半区（网页内真可点的交互演示台 — Interactive Live Playground）**：
  - 采用高还原度的 **左右分屏拟真桌面窗口**：
    - **左侧：模拟 JDeck 桌面端卡片**，列出 `Java 25 (Temurin)`、`Java 21 (Oracle)`、`Java 17 (Corretto)`、`Java 11 (Microsoft)`、`Java 8 (Zulu)`，以及两个模拟项目目录（`legacy-erp (JDK 8)` / `cloud-api (JDK 21)`）。
    - **右侧：模拟实时终端（支持切换 CMD / PowerShell / macOS zsh 标签）**。
  - **真实交互体验**：
    - 访客点击左侧任意 JDK 的「启用」按钮，右侧终端**无需重启窗口**，立刻实时输出：
      ```text
      $ java -version
      openjdk version "17.0.21" ...
      $ where java
      C:\Users\dev\.jdeck\shims\java.exe
      ```
    - 访客点击模拟项目目录（如 `cd ~/workspace/legacy-erp`），右侧终端自动展示命中 `.java-version` / `config.projects`，`java -version` 自动切换为 JDK 8，离开目录自动恢复全局版本！
    - 顶部提供「一键演示热切换动画」自动播放按钮，方便初次访客 5 秒看懂 JDeck 的魔力。

### 板块 3：Bento Grid 核心能力便当盒（6 张聚光灯交互卡片）
采用 `12 列` 不对称 Bento 网格布局，每张卡片配专属微视觉元素：
1. **跨 7 列 · 原生 Rust Shim 毫秒热切换**：动态光束 SVG 流程图（`Terminal` → `jdeck-shim` → `目标 JDK`），强调零重启终端、零系统污染。
2. **跨 5 列 · 零配置项目级隔离（Projects）**：可视化展示自动解析 `pom.xml` / `build.gradle.kts` 并高亮「一键对齐推荐版本」。
3. **跨 5 列 · Foojay 一键 JDK 商店**：6 大发行商徽章墙（Temurin / GraalVM / Corretto / Zulu / Microsoft / Liberica）+ 流式下载进度条 + `SHA-256 Verified` 安全锁标。
4. **跨 7 列 · Windows CMD & PowerShell 免管理员一键打通**：可视化展示如何自动识别系统 `Machine PATH` 抢占并通过 AutoRun / Profile 托管块零提权接管，支持一键备份与 `compare-before-restore` 安全回滚。
5. **跨 6 列 · Maven & Gradle 国内镜像管家**：阿里云 / 腾讯云 / 华为云 / 官方源胶囊切换微交互，强调零侵入项目、自动备份 `settings.xml` 与 `init.d`。
6. **跨 6 列 · 伴生 CLI + 环境体检 Doctor**：右侧放微型体检得分环（`100 分`）与 `jdeck ls / use 21 / local 17 / doctor` 终端命令演示。

### 板块 4：底层架构与解析优先级可视化（Under the Hood）
- **交互式 4 级解析优先级流图**：
  1. `JDECK_JAVA_VERSION`（当前会话临时覆盖）
  2. `.java-version` / `.jdeck.json`（项目目录就近声明）
  3. `config.json -> projects`（无侵入全局路径映射）
  4. `global_jdk_id`（全局默认版本）
  - 鼠标悬停/点击任意一级，高亮说明命中规则与使用场景。
- **Rust Workspace 三端复用架构图**：展示 `jdeck-core` 如何同时驱动 `GUI (Tauri v2)`、`jdeck-shim (397 KiB)` 与 `jdeck-cli`，并列出工程硬指标（安全原子写入、进程文件锁、SHA-256 校验、跨平台 CI 矩阵）。

### 板块 5：方案对比矩阵（Why JDeck?）
清晰对比 4 种常见方案（**JDeck** / 手动改环境变量 / CLI 工具 SDKMAN!·jEnv / 重型全栈面板）：
- 覆盖维度：Windows 原生体验、macOS 原生体验、切换免重启终端、图形化下载与体检、项目级自动隔离、Maven/Gradle 镜像管理、安装包体积。

### 板块 6：多平台下载中心（Download & Verify）
- 启动时异步请求 `https://api.github.com/repos/ruY9527/JDeck/releases/latest`（带 5 秒超时与静态 `v0.3.0` 兜底，失败时不报错、平滑展示稳定兜底链接）。
- 按 **Windows** 与 **macOS** 双标签/双列卡片展示：
  - **Windows x64**：NSIS 安装程序（推荐）、MSI 企业安装包、Portable 便携免安装 ZIP；
  - **macOS**：Apple Silicon (`arm64`)、Intel (`x64`)、Universal `.dmg`；
  - 提供一键复制 SHA-256 校验命令与 GitHub Releases 全部历史版本入口。

### 板块 7：极简 Footer
- 品牌 Slogan、MIT 开源协议声明、快捷链接（GitHub Repo / Releases / CHANGELOG / Issues / 中文 README / English README）。

---

## 三、技术架构与目录设计（零额外依赖安装、无缝集成）

为避免重复安装 `node_modules` 并保持 100% 离线可构建，直接复用仓库根部已安装好的 **React 19 + TypeScript + Vite 6 + Tailwind CSS v4 + Lucide React**：

```text
JDeck/
├── website/                        # 官网独立源码目录（与桌面端 src/ 彻底解耦）
│   ├── index.html                  # 含完整 SEO Meta、Open Graph 社交卡片、SVG Favicon
│   ├── public/
│   │   ├── favicon.svg             # 矢量 JDeck Logo
│   │   ├── og-cover.svg            # 社交分享预览图
│   │   └── 404.html                # GitHub Pages 404 回落页
│   └── src/
│       ├── main.tsx
│       ├── App.tsx
│       ├── styles.css              # Tailwind v4 + 聚光灯/网格/流光/主题 Token
│       ├── i18n/
│       │   ├── zh.ts               # 官网完整中文文案
│       │   ├── en.ts               # 官网完整英文文案（强类型 100% Key 对齐）
│       │   └── index.ts
│       ├── lib/
│       │   └── github.ts           # GitHub Latest Release & Star 数安全拉取 + 兜底数据
│       └── components/
│           ├── Navbar.tsx
│           ├── Hero.tsx
│           ├── InteractiveDemo.tsx # 可交互模拟 JDeck 桌面端 + 实时终端联动台
│           ├── BentoFeatures.tsx   # 6 张鼠标聚光灯 Bento 卡片
│           ├── Architecture.tsx    # 交互式 4 级解析优先级 + Workspace 架构图
│           ├── Comparison.tsx      # 竞品方案对比表
│           ├── DownloadSection.tsx # 多平台下载卡片 + 自动拉取 Release 资产
│           └── Footer.tsx
├── vite.config.website.ts          # 独立官网 Vite 构建配置（base: '/JDeck/'，outDir: 'dist-website'）
├── tsconfig.website.json           # 官网独立 TypeScript 类型检查配置
├── tests/
│   └── website.test.mjs            # 官网单元测试（i18n 字典对齐、Release 资产匹配、兜底逻辑）
└── .github/workflows/
    └── pages.yml                   # GitHub Pages 全自动构建与部署流水线
```

### 关键配置细节
1. **`vite.config.website.ts`**：
   - `root: 'website'`
   - `base: process.env.WEBSITE_BASE ?? '/JDeck/'`（部署到 `https://ruy9527.github.io/JDeck/` 时静态资源 100% 正确加载；本地预览时同样兼容）
   - `build.outDir: '../dist-website'`、`emptyOutDir: true`
2. **`package.json` 新增脚本（不改动现有桌面端脚本）**：
   - `"web:dev": "vite --config vite.config.website.ts --host 127.0.0.1 --port 4173"`
   - `"web:typecheck": "tsc -p tsconfig.website.json --noEmit"`
   - `"web:build": "npm run web:typecheck && vite build --config vite.config.website.ts"`
   - `"web:preview": "vite preview --config vite.config.website.ts --host 127.0.0.1"`
3. **`.gitignore`**：补充 `/dist-website/`，避免产物入库。
4. **`.github/workflows/pages.yml`**：
   - 权限：`contents: read`、`pages: write`、`id-token: write`；
   - 触发：`push` 到 `master`（paths: `website/**`, `vite.config.website.ts`, `tsconfig.website.json`, `package.json`, `package-lock.json`, `.github/workflows/pages.yml`）+ `workflow_dispatch`；
   - 步骤：`actions/checkout@v4` → `actions/setup-node@v4`（Node 22 + npm cache）→ `npm ci` → `npm test` → `npm run web:build` → `actions/configure-pages@v5` → `actions/upload-pages-artifact@v3`（path: `dist-website`）→ `actions/deploy-pages@v4`。

---

## 四、验收标准

| 检查项 | 验收要求 |
| :--- | :--- |
| 类型检查与构建 | `npm run web:typecheck`、`npm run web:build` 退出码 0，生成干净的 `dist-website/` |
| 桌面端零影响 | 原有 `npm run typecheck`、`npm run build`、`npm test`、Rust 检查不受任何影响 |
| 官网专项测试 | `tests/website.test.mjs` 通过：中英字典 100% Key 对齐、GitHub Release 资产匹配与离线兜底逻辑正确 |
| 交互与视觉实测 | 本地启动预览，验证暗/亮主题切换、中/英双语切换、InteractiveDemo 点击 JDK 与项目目录联动终端、移动端/桌面端响应式布局无溢出、所有静态资源在 `/JDeck/` base 路径下无 404 |
| CI 流水线校验 | `.github/workflows/pages.yml` YAML 语法与 GitHub Pages 官方 Action 配置完整有效 |
