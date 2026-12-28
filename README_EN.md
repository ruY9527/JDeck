# JDeck

**Other languages / 其他语言:** [简体中文](README.md)

The modern visual control deck for your Java environments.

JDeck is a Windows / macOS Java environment manager built with Tauri v2, Rust and React. It turns three questions — which JDKs exist on this machine, which one is active, and which one a given project should use — into visual, reversible and scriptable operations. The authoritative design lives in the [project plan](plan/JDeck_Plan.md) and the latest GA release plan [`plan/V1_0_PLAN.md`](plan/V1_0_PLAN.md); per-milestone verification is recorded in [PROGRESS](plan/PROGRESS.md) and the release history in [CHANGELOG](CHANGELOG.md).

Version `1.0.0` (GA) builds on `v0.4.0`–`v0.6.0` (JVM radar, multi-version Maven/Gradle hot switching, global command palette, full-toolchain `.jdeck.json`, Gradle-aware sanitized snapshots, Unix shell integration core, and modular `.rs` splits) by wiring **Unix shell desktop UI**, **project `.jdeck.json` export**, **Doctor `.jdeck.json` validation**, **CLI `status` / `jdk import`**, and **aligned README documentation**.

## Capabilities

- **JVM radar**: cross-platform list of running Java processes, listening ports, memory and `-Xmx` / Spring profile flags, with JDK attribution; termination is allowed only after a second JVM check, and thread dumps come from the target JDK's own `jstack` / `jcmd`.
- **Multi-version Maven**: local import, curated online installs (SHA-512, streaming progress, cancellation), activation and per-project binding; the `mvn` shim honours `JDECK_MAVEN_VERSION` > project binding > global activation and injects `M2_HOME` / `MAVEN_HOME` / `JAVA_HOME`.
- **Global command palette**: `Ctrl/Cmd+K` fuzzy search to switch JDK / Maven / mirrors, navigate pages, open bound projects, toggle theme and language, and run the environment check.
- **Sanitized snapshots**: export a version-and-preferences-only JSON (no paths, user names or credentials); import it on another machine, preview the diff and confirm what to apply.
- Scan and import local JDKs with version, vendor, architecture and macOS `.jdk/Contents/Home` detection.
- Native shims forward Java tools while preserving arguments, binary stdio, exit codes and the child `JAVA_HOME`.
- Installed / Settings pages, native tray and system theme kept in sync.
- Foojay Disco v3 filtering by version / vendor / LTS, HTTP / SOCKS5 proxy, live progress, cancellation, SHA-256 verification and ZIP / tar.gz installation.
- Projects detect Maven / Gradle declarations plus local version files, bind a JDK per directory, align to the recommended version and switch automatically through the real shim.
- Windows CMD `AutoRun` and PowerShell 5.1 / 7+ profile integration, both idempotent; a second launch focuses the existing window.
- **Build tools deck**: Maven and Gradle tabs. Maven switches between the official, Aliyun, Tencent Cloud and Huawei Cloud mirrors, edits the local repository and preserves all other XML; Gradle injects mirrors through the official `init.d` hook, never touches a project's `build.gradle`, and reports `caches` size, `gradle` version and the backup list.
- **Bilingual UI**: a zero-dependency, strongly typed TypeScript dictionary drives the whole interface, the native tray menu and the tooltip (follow system / Simplified Chinese / English).
- **In-app update check**: reads GitHub Releases through the system `curl`, compares versions with `semver`, recommends the installer for the current OS / architecture, and only opens `https://github.com` links.
- `jdeck` companion CLI with `ls`, `current`, `use`, `local`, `projects` and `doctor`, sharing the same config and file lock as the GUI.
- Doctor inspects PATH, Oracle `javapath`, `java` / `javac` origins, the fixed `current` path and shell configuration, with backup-based rollback for user environment changes.

## Pages

| Page | Purpose |
| :--- | :--- |
| Installed | Current JDK card, activation, shim verification, import and managed removal |
| Projects | Maven / Gradle recommendations, per-project bindings, one-click alignment |
| Download | Foojay catalog, concurrency limits, progress and cancellation |
| Processes | JVM processes, ports and flags, thread dumps, guarded termination |
| Build tools | Maven versions, Gradle / Maven mirrors, repositories and caches, backup restore |
| Doctor | Score, per-check results, automatic fixes, manual guidance, environment rollback |
| Settings | Storage, terminal and desktop, proxy, appearance and language, about and updates |

## Architecture

```mermaid
flowchart TD
  UI[React + TypeScript + Zustand + i18n] -->|IPC| App[Tauri v2 + native tray]
  App --> Core[jdeck-core]
  Shell[Terminal java command] --> Shim[jdeck-shim]
  Shim -->|Read config, pick version| Java[Real JDK child process]
  Core --> Config[Atomic config + environment backups]
  Shim --> Config
  Core --> OS[Windows / macOS isolated modules]
  Core --> Download[System curl / bsdtar + SHA-256]
  Core --> Updater[GitHub Releases + semver]
  Core --> Mirrors[Maven XML / Gradle init.d]
  Core --> Radar[JVM radar + jstack]
  Core --> Snapshot[Sanitized snapshot]
  CLI[jdeck CLI] --> Core
```

`crates/jdeck-core` holds configuration, selection, scanning, downloads, project bindings, Maven / Gradle configuration, the update check, environment transactions and diagnostics; the `manager` and `downloads` features can be disabled. `crates/jdeck-cli` parses arguments with the standard library only and reuses core. `crates/jdeck-shim` enables just the lightweight selection logic — no Tauri, network, hashing, registry or GUI dependencies (`cargo check -p jdeck-core --no-default-features` is a permanent gate). `src-tauri` owns the desktop lifecycle, IPC, background jobs, tray and events; the frontend never touches the filesystem directly.

## Development

Requirements: Node.js 22+, stable Rust, Windows MSVC C++ Build Tools / WebView2, or macOS Xcode Command Line Tools. Downloads and update checks use the system `curl`; archives are unpacked with the BSD tar that supports ZIP / tar.gz. Doctor verifies both programs exist.

```sh
npm ci
cargo fetch --locked
npm run prepare:shim
npm run tauri -- dev
```

On Windows, an existing local build can be started from the project root with `./scripts/start-jdeck.ps1` (`-Build` rebuilds first, `-ProfileDirectory <absolute path>` selects an isolated profile).

If Windows refuses to create the `current` junction and no user `JAVA_HOME` synchronization is enabled and no previous `current` exists, activation commits only the shim switch and the page keeps reporting that the fixed path is not ready — point your IDE at the real JDK directory instead. When synchronization is enabled, a previous `current` exists or any other error occurs, activation stops and keeps the previous state. JDeck never requests elevation or relaxes file permissions.

The preparation script compiles the shim and CLI from the local cache only; `beforeDevCommand` / `beforeBuildCommand` re-prepare the architecture-matching binaries and bundle them as resources, so an installed app does not depend on the source tree.

### Offline gates

With dependencies already fetched, everything runs offline (this is the exact `v1.0.0` gate set):

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --offline --locked
cargo clippy --workspace --all-targets --offline --locked -- -D warnings
cargo test --workspace --offline --locked --no-fail-fast
cargo check -p jdeck-core --no-default-features --offline --locked
npm run typecheck
npm test
npm run build
npm run web:typecheck
npm run web:build
```

Windows aggregate verification (stops at the first failure; `-ContinueOnFailure` collects everything and still exits non-zero):

```powershell
.\scripts\verify-project.ps1
.\scripts\verify-project.ps1 -Online -Proxy http://127.0.0.1:7897
```

### Test suite

The `v0.4.0` baseline is **137 Rust tests + 28 Node tests**, all passing with 0 ignored:

| Group | Count | Coverage |
| :--- | ---: | :--- |
| `src-tauri` | 6 | Download job registry, stale events, bilingual tray mapping |
| `jdeck-cli` | 8 | Real binary subcommands and error exit codes |
| `jdeck-core` unit | 107 | Config, selection, shims, environment transactions, downloads, multi-version Maven, Gradle, updater, JVM radar, sanitized snapshots |
| `jdeck-core` integration | 9 | Real scanning and config write atomicity |
| JVM guard | 2 | Controlled non-Java child is never signalled; dumps stay in a temporary home |
| Shim forwarding | 3 | Real child argv / stdio / exit codes / `JAVA_HOME` |
| Project bindings | 1 | Real shim switching across projects |
| Maven hot switch | 1 | Real `mvn` shim switching and variable injection |
| Node | 28 | Launcher architectures, progress races, desktop i18n and website tests |

Every test that writes to disk uses temporary directories and isolated registry keys — the real `~/.gradle`, `~/.m2`, `HKLM` and user terminal profiles are never touched.

## Usage

1. Open Installed, wait for the scan or import a complete JDK directory. After enabling a version, Settings can initialize the user PATH.
2. Open a new terminal once after the first PATH setup. Later version switches from the window or tray take effect in the same terminal on the next `java -version`.
3. For IDEs that read `JAVA_HOME` directly, enable user `JAVA_HOME` synchronization in Settings and point the IDE at `~/.jdeck/current`. Running programs do not refresh inherited variables, so an IDE may need a reload.
4. Download filters by vendor and version, verifies SHA-256 and installs; at most two JDKs download at once. Downloads continue while the app is in the tray and are cancelled with temporary files cleaned up on exit.
5. Projects inspect a directory, recommend a Java version and bind a JDK. By default only the JDeck config changes; `.java-version` is written only when explicitly requested.
6. The terminal section manages CMD and PowerShell 5.1 / 7+ separately. Profiles only keep the JDeck-marked block; edits outside the block survive uninstall.
7. Build tools switch between Maven and Gradle. Every change is backed up to `JDECK_HOME/backups` first and restores use compare-before-restore; Gradle only writes `init.d/jdeck-mirrors.gradle` and refuses to overwrite scripts JDeck does not own or that were edited by hand.
8. Settings → Appearance and language switches follow system / Simplified Chinese / English and updates the UI and tray immediately; About and updates checks for a new release and opens the download page.
9. The CLI lives at `<JDECK_HOME>/shims/jdeck.exe` (macOS: `jdeck`) once shims are deployed; only `jdeck local <major> --file` writes a project version file.
10. Doctor offers automatic fixes plus manual guidance. Before restoring a backup it verifies the current content still matches the post-operation state and refuses to overwrite later user edits.

If a **machine-level PATH** entry shadows the user PATH on Windows, user-level writes cannot change that order. Follow the Doctor guidance and adjust the machine entry manually; JDeck only reads and writes HKCU user variables.

On Windows, `current` is a directory junction and `WM_SETTINGCHANGE` is broadcast. On macOS a symlink plus a marked comment block in `.zshrc` / `.bash_profile` is used, with the original content saved first; symlinked shell profiles require manual integration.

### CLI commands

`jdeck` shares the same `config.json` and file lock as the GUI, so both can run concurrently.

| Command | Purpose |
| :--- | :--- |
| `jdeck --version` / `jdeck --help` | Version (from `CARGO_PKG_VERSION`) and usage |
| `jdeck ls` / `jdeck list` | List registered JDKs, marking the global and the effective selection |
| `jdeck current` | Show the global choice and the resolved directory selection |
| `jdeck use <id\|major>` | Switch the global JDK |
| `jdeck local <major>` | Bind the current directory only (`.jdeck.json`) |
| `jdeck local <major> --file` | Additionally write `.java-version` (opt-in project change) |
| `jdeck projects` | List project bindings and their recommendation status |
| `jdeck doctor` | Read-only environment diagnosis, changes nothing |

## Shim precedence

| Priority | Source |
| --- | --- |
| 1 | `JDECK_JAVA_VERSION`, either a JDK ID or a version prefix |
| 2 | `.java-version` / `.jdeck.json` walking up from the current directory; nearest directory wins, `.java-version` wins inside the same directory |
| 3 | Longest matching directory prefix in the `projects` config |
| 4 | `global_jdk_id` |

An explicit version without a match returns an error instead of silently using another JDK. The default data directory is `~/.jdeck`; set an absolute `JDECK_HOME` for an isolated profile. Existing `schema_version: 1` configs gain new defaults (such as `language`), so `v0.1.0` / `v0.2.0` configs upgrade in place.

## Safety and rollback boundaries

**Downloads and installs** use system TLS with no HTTP downgrade; the proxy setting stays local. Packages without a trusted SHA-256 are rejected. Archives are path-checked before extraction, directory traversal and escaping links are refused, and the staging directory is excluded from scans. A JDK is only moved into place and registered after verification identifies exactly one complete, native-architecture installation.

**Removal**: imported entries are unregistered only. Managed entries require a matching install record, controlled storage path and JDK ID; the active or project-bound JDK cannot be deleted.

**Maven**: only the JDeck-marked `mirror` and `localRepository` are replaced; `servers` / `profiles` / `proxies`, unknown mirrors, comments and CDATA are preserved. Restores verify the file still matches the post-backup state.

**Gradle**: writes `<GRADLE_USER_HOME or ~/.gradle>/init.d/jdeck-mirrors.gradle` with a fixed `// Managed by JDeck - Gradle mirrors` header. A hand-edited managed script (matching no preset) or a foreign file with the same name is never overwritten. Every write or removal is backed up first, replaced atomically, and restores also run compare-before-restore.

**Update checks** request only `https://api.github.com/.../releases/latest` through the system `curl` with the configured proxy; nothing is downloaded, replaced or installed silently. `open_external_url` accepts only `https://` links whose host is `github.com` or a subdomain, rejecting credential URLs and every other scheme. The future signed auto-update path is documented in [RELEASE_SIGNING.md](plan/RELEASE_SIGNING.md).

## Build and release

```sh
node scripts/prepare-shim.mjs
npm run tauri -- build --bundles nsis,msi -- --offline --locked
node scripts/verify-bundle.mjs --target=x86_64-pc-windows-msvc --host
```

Windows produces NSIS / MSI, macOS produces `.app` / `.dmg`. The installer toolchains (NSIS / WiX) need one networked preparation; the Rust offline flags do not replace them. For cross-compilation set both `JDECK_BUILD_TARGET` and the CLI `--target` to the same triple; Apple universal needs both Rust targets and the preparation script merges the shim with `lipo`.

[GitHub Actions](.github/workflows/desktop.yml) runs formatting, compilation, clippy, the full test suite, the minimal shim check, `npm test` (including i18n dictionary parity) and the frontend build on Windows x64 / arm64 and macOS arm64 / Intel before any bundling; the Windows runners additionally produce a portable ZIP via `package-portable.ps1 -Build`, and all artifacts ship with `v*` tags into a draft release. Signing certificates and Apple notarization are not configured, so workflow artifacts are unsigned.

A Windows portable package (optionally with sources) needs no NSIS / WiX:

```powershell
.\scripts\package-portable.ps1 -Build -IncludeSource
```

Unzip into a writable directory and run `Start-JDeck.cmd`. The app, shim and CLI resources stay side by side, with config and WebView data in a sibling `data` directory. This is a real release build, but it does not replace the NSIS / MSI installers or macOS / arm64 acceptance.

Released under the [MIT License](LICENSE).

References: [Tauri v2 configuration](https://v2.tauri.app/reference/config/), [Gradle init scripts](https://docs.gradle.org/current/userguide/init_scripts.html), [Foojay Disco API](https://github.com/foojayio/discoapi), [GitHub Releases API](https://docs.github.com/en/rest/releases/releases), [GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).
