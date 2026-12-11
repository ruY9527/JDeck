# 发布签名与热更新（预留方案）

> 状态：**预留**。`v0.3.0` 只实现「检查更新 + 打开下载页」，不做静默自动更新。
> 本文记录将来启用 Tauri Updater 签名热更新所需的密钥、配置与 CI 步骤，供后续里程碑直接执行。

---

## 1. 为什么现在不做静默更新

| 关注点 | 现状（v0.3.0） |
| :--- | :--- |
| 更新检查 | 应用内 `check_for_updates` 通过系统 `curl` 读取 GitHub Releases `latest`，`semver` 比较后提示，用户点「前往下载页」手动安装 |
| 完整性 | 发布产物由 `output/v0.3.0-windows-SHA256SUMS.txt` 与 `scripts/verify-bundle.mjs` 校验 |
| 静默更新 | 未启用：需要签名密钥、更新清单（`latest.json`）与 CI 密钥注入，任一环节缺失都会把「自动更新」变成供应链风险 |

因此本文件只定义**将来**的落地路径，当前代码不含 Updater 插件，也没有任何自动下载/自动替换行为。

---

## 2. 启用 Tauri Updater 的前置条件

1. **签名密钥对**（Tauri updater 使用 minisign/ed25519）：
   - 私钥 `jdeck.key` **只**存在于 CI Secret，绝不入仓库，也绝不打包进产物；
   - 公钥 `jdeck.key.pub` 写入 `src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`。
2. **`updater` 能力与插件**：
   - `src-tauri/Cargo.toml` 增加 `tauri-plugin-updater`；
   - `src-tauri/capabilities/default.json` 增加 `updater:default`；
   - `lib.rs` 注册 `tauri_plugin_updater::Builder::new().build()`。
3. **更新清单端点**：`https://github.com/<owner>/<repo>/releases/latest/download/latest.json`，
   由发布流程生成，字段示例：

   ```json
   {
     "version": "0.4.0",
     "notes": "Release summary",
     "pub_date": "2027-01-01T00:00:00Z",
     "platforms": {
       "windows-x86_64": { "signature": "<sig>", "url": "https://github.com/<owner>/<repo>/releases/download/v0.4.0/JDeck_0.4.0_x64-setup.exe.zip" }
     }
   }
   ```

4. **离线约束**：`tauri-plugin-updater` 及其依赖必须先在本地 Cargo 缓存中存在，否则与「离线锁死」红线冲突；
   若不满足，就把本方案继续停留在「检查 + 手动下载」，不要联网拉新 crate。

---

## 3. 密钥生成与保管

```bash
# 1) 生成密钥对（只在一台受控机器上执行一次）
npx tauri signer generate -w ~/.tauri/jdeck.key

# 2) 立即把私钥内容写入 GitHub Actions Secret，然后从本机删除
#    JDECK_UPDATER_PRIVATE_KEY      = 私钥全文（含 BEGIN/END 行）
#    JDECK_UPDATER_PRIVATE_KEY_PASSWORD = 生成时设置的密码

# 3) 只把公钥（jdeck.key.pub 的单行内容）提交到仓库
```

红线：

- 私钥**不得**出现在仓库、日志、Issue、构建产物或 `output/` 目录中；
- 轮换密钥时旧公钥需保留一个版本的兼容窗口，否则老版本无法验证新清单；
- 若私钥泄露，立即撤销并发布一次「强制升级」说明，不要尝试悄悄替换。

---

## 4. CI 配置步骤（`.github/workflows/desktop.yml`）

1. 在仓库 Settings → Secrets and variables → Actions 中新增：
   - `JDECK_UPDATER_PRIVATE_KEY`
   - `JDECK_UPDATER_PRIVATE_KEY_PASSWORD`
2. 打包 job 增加环境变量（仅 `v*` 标签触发时注入）：

   ```yaml
   env:
     TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.JDECK_UPDATER_PRIVATE_KEY }}
     TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.JDECK_UPDATER_PRIVATE_KEY_PASSWORD }}
   ```

3. `tauri.conf.json` 增加：

   ```json
   "plugins": {
     "updater": {
       "endpoints": ["https://github.com/<owner>/<repo>/releases/latest/download/latest.json"],
       "pubkey": "<jdeck.key.pub 内容>",
       "windows": { "installMode": "passive" }
     }
   }
   ```

4. 打包命令追加 `--config src-tauri/tauri.updater.conf.json`，并在产物上传后生成 `latest.json`。
5. 发布前门禁不变：`cargo fmt/clippy/test` + `verify-bundle.mjs` 必须为 0，签名产物同样要过 SHA-256 清单。

---

## 5. 与当前实现的衔接点

| 现有实现 | 将来替换/扩展 |
| :--- | :--- |
| `crates/jdeck-core/src/updater.rs`：`latest_release_url` / `evaluate_release` / `recommended_asset` | 保留为「手动更新」通道与离线友好兜底 |
| `check_for_updates` 命令（系统 `curl` + `semver`） | 可作为 Updater 插件不可用时的回退路径 |
| `open_external_url`（仅 `https://github.com` 白名单） | 静默更新启用后仍用于「查看版本说明」 |
| `UpdateCheckResult` 结构 | 可增加 `signature` / `download_url` 字段，但不得削弱现有 HTTPS 校验 |

---

## 6. 验收清单（启用时逐项勾选）

- [ ] 私钥只存在于 Secret，`git grep` 全仓库无泄漏
- [ ] `latest.json` 由 CI 生成并通过签名校验
- [ ] 旧版本（如 `v0.3.0`）能正确拒绝签名不符的清单
- [ ] 更新失败时保留旧版本可运行，且给出可读错误
- [ ] `verify-bundle.mjs`、SHA-256 清单与 `PROGRESS.md` 同步记录
