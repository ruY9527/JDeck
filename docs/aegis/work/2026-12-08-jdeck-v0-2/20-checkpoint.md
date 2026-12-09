# 检查点

- 状态：v0.2.0 M6–M8、审查修复、最终三包与发布验收全部完成；无阻塞。
- 最终门禁：`pwsh-965d3f49f6a149e2` 退出 0；Rust 96/96（src-tauri 4、CLI 8、core lib 71、core integration 9、shim forwarding 3、project binding 1），Node 6/6，fmt/clippy/no-default/typecheck/build 全绿。
- 最终重建：`pwsh-7e47cb1ad4354aa0` 退出 0；显式 verify-bundle 退出 0，prepared/packaged Shim 406,016 字节、CLI 766,464 字节一致。
- 最终 smoke：release CLI 全命令在隔离 home/project 中退出 0；最终便携 GUI 首实例运行、第二实例退出 0，隔离 config 创建成功。
- 最终产物：portable `output/portable/JDeck_0.2.0_x86_64-pc-windows-msvc_portable_e12135eac4cd.zip`；NSIS `target/release/bundle/nsis/JDeck_0.2.0_x64-setup.exe`；MSI `target/release/bundle/msi/JDeck_0.2.0_x64_en-US.msi`。
- 摘要：`output/v0.2.0-windows-SHA256SUMS.txt`；详细记录：`plan/PROGRESS.md` 末尾 v0.2.0 最终发布验收。
- 约束遵守：未新增外部 crate/npm，未修改或 ignore 旧测试，未写真实 Profile/settings.xml/HKLM，未做 Git commit/push；预存未跟踪 `plan/V0_2_PLAN.md` 保留。
- 已知非阻塞验证边界：未做真实安装器安装/卸载、深色界面人工视觉检查、断电/杀软故障实验；这些纳入人工体验清单，不作为已自动化验证声明。
- DriftCheckDraft：stop，目标已达成。
