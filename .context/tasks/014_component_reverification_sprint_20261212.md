# 014 Component reverification sprint checklist — 2026-12-12

- Plan: `.context/plans/014_component_reverification_sprint_20261212.md`

## 使用规则

本文件是仓库内本期唯一执行清单，所有后续控件复验、修复、原生运行和未完成原因都必须回写这里

- `⬜ 未做` 表示该行剩余验收尚未开始，完成时间写 `—`
- `🔄 正在做` 表示已有明确负责人、证据路径和下一步命令
- `✅ 已完成` 只表示该行所写验收确已通过，必须填写实际完成时间、提交或 receipt 路径；不得用局部 scoped pass 关闭更大的剩余验收项
- 每个独立工作项单独打勾；`⏸️ 暂停` 不算完成，未做/正在做项意味着本期尚未完成
- GPUI 测试窗口、CI 编译、打包成功都不能单独证明物理原生、真实读屏、跨平台或全库覆盖
- 失败运行保留原件，不重复执行没有改变输入、源码、ELF 或 observer 合同的失败方法
- 主工作区有用户 WIP，不执行 reset、clean、restore、整树覆盖或无关提交

## 当前基线

| 项目 | 状态 |
|---|---|
| 最近主线自动化批次 | `🔄 正在做`；workspace 检查和现有核心、Gallery、Docs、打包及策略测试通过，原生 harness 不可用，逐控件清单仍开放 |
| 本期清单建立 | `✅ 已完成` |
| 清单建立时间 | `2026-12-12 20:10:32 Asia/Shanghai` |
| 已发布 main | `c42b15e7` (Transfer code delivery; ledger-only follow-up may advance main) |
| 本期交付 checkout | `/home/neo/liora-sdk-readme-400.fq29El/repo` |
| 主工作区起始 HEAD | `8f8527a9320cd0acc801b58c1104a7922bb94645` |
| 主工作区 WIP | 保留未动，当前有用户修改 |
| 本期总状态 | `🔄 正在做` |

## 主线聚合验证补充 — 2026-12-25

- 当前工作区保留用户未提交修改；以下结果证明该工作区的构建和指定测试，不代表所有修改均已提交或发布。
- `CARGO_BUILD_JOBS=1 cargo check --workspace --all-targets --locked --offline` 退出 0。此前 `liora-icons-material` 的 SIGKILL 未在本次单并发检查中出现；仍有既有 unused dependency、测试 unused import/mut 和未处理 Result 警告，P2-01 不关闭。
- `CARGO_BUILD_JOBS=1 cargo test -p liora-components --lib navigation_menu --locked --offline`：7 passed。
- `CARGO_BUILD_JOBS=1 cargo test -p liora-gallery --lib timer --locked --offline`：3 passed。
- `CARGO_BUILD_JOBS=1 cargo test -p liora-docs --bin check_snippets timer --locked --offline`：6 passed。
- 图表卸载清理已提交 `22abe3920b`，覆盖 AreaChart、BarChart、CandlestickChart、LineChart、PieChart；此前 AreaChart 数据更新、模式切换、卸载回归通过，组件库测试 1106 passed、1 ignored。该 AreaChart 回归仍属于用户未提交修改，未随修复提交带入。
- 本次未启动真实 Gallery/Docs 窗口；不据此关闭 NavigationMenu popup 主题、Timer 真实倒计时、读屏、IME 或跨平台验收。
- 后续连续聚合检查：组件 15 个 integration targets 合计 48 passed（`divider_render`、`group_renderers`、`locale_retention`、`palette_dispatch`、`segmented_dispatch`、`status_controls`、`transfer_dispatch` 共 9；`cascader`、`image`、`color_picker`、`group_layout`、`transfer`、`upload`、`autocomplete`、`text_document_markers` 共 39）。Gallery `--lib` 95 passed；Docs `--bin check_snippets` 12 passed；Docs `--bin liora-docs` 129 passed、1 ignored。均使用 `CARGO_BUILD_JOBS=1 cargo test ... --locked --offline`，无失败。
- 工具和配套库：`cargo test -p liora-packager -p liora-updater -p liora-tray --lib --locked --offline` 67 passed、1 ignored；`cargo test -p xtask package --locked --offline` 18 passed。`python -m unittest scripts.test_runtime_verify scripts.test_owned_process scripts.test_cargo_packager_permissions scripts.test_verify_macos_app scripts.test_audit_sdk_policy` 运行 41 项，40 passed、1 skipped；`python scripts/audit_sdk_policy.py` 退出 0。
- 真实窗口前置阻塞：台账记录的 `/home/neo/liora-lifecycle-harness.eFEWBD` 不存在；未找到该目录，不能运行原有 owned-display 场景。本轮没有改用真实桌面，也没有执行运行验证脚本中的系统安装/卸载路径。上述测试不能关闭 P2-06 的真实托盘、更新、安装验收。

## 已完成交付与证据

| ID | 工作项 | 状态 | 完成时间 | 证据 |
|---|---|---|---|---|
| DONE-01 | Steps 垂直 connector 固定 40px 高度，消除节点重叠 | `✅ 已完成` | `2026-12-12 19:18:12 +08:00` | commit `170ecf1d`，`crates/liora-components/src/steps.rs` |
| DONE-02 | Steps 与 Result 公共 GPUI 行为回归，覆盖绘制、布局、点击、键盘激活、重绘清理 | `✅ 已完成` | `2026-12-12 19:18:12 +08:00` | `crates/liora-components/tests/status_controls.rs`，2 passed |
| DONE-03 | Steps/Result 发布前 workspace 与 all-target 检查 | `✅ 已完成` | `2026-12-12 19:42:01 +08:00` | receipt `/home/neo/liora-claude-reaudit-20261208/status-controls-1a1QgcnO/publication-receipt.json` |
| DONE-04 | Steps/Result 精确 head 的 Quality、Package、Runtime CI | `✅ 已完成` | `2026-12-12 19:42:01 +08:00` | Quality `48968148710`，Package `48968148658`，Runtime `48969998114` |
| DONE-05 | Table 与 VirtualizedTable sibling identity、click/scroll isolation scoped delivery | `✅ 已完成` | `2026-12-12 12:54:28 +08:00` | commit `cddc1ced`，25 focused tests，native boundary remains open |
| DONE-06 | Autocomplete Escape propagation 与 Loading behavior regression | `✅ 已完成` | `2026-12-12 12:22:53 +08:00` | commit `c3a783ff`，scoped behavior evidence，native boundary remains open |
| DONE-07 | QR distributable multi-code repair | `✅ 已完成` | `2026-12-11 22:44:37 +08:00` | commit `01334bd6`，SDK scoped pass；后续依赖升级 regression 另列 |
| DONE-08 | Collapse 与 Slider bounded Linux native interaction | `✅ 已完成` | `2026-12-09 05:48:07 +08:00` | commit `7b9b2989`，scoped native pass；跨平台、读屏、IME 和完整行为边界另列 |

## P0 立即工作项

| ID | 工作项与验收明细 | 状态 | 完成时间 | 下一步与完成证据 |
|---|---|---|---|---|
| P0-01 | CommandPalette public GPUI regression：去除重复 key binding 注册，打开后断言 `is_open`，补 Up 反向导航，记录具体 callback command ID | `✅ 已完成` | `2026-12-12 21:31:02 +08:00` | 改后 focused test `cargo test -p liora-components --test palette_dispatch` 1 passed，`rustfmt --edition 2024 --check` 与 `git diff --check` 通过；独立 code review `APPROVE`；证据 `/home/neo/liora-claude-reaudit-20261208/status-controls-1a1QgcnO/palette_dispatch-reviewed.log`。补充修复 `141e4152` 已推送至 `fix/command-palette-group-renderers-20261214`。Gallery smoke 删除 `init_liora` 后重复注册的 Escape，SDK 与 Gallery 均断言绑定数为 1，修正初始化文档。`palette_dispatch` 1 passed，Gallery headless smoke PASS，rustfmt 与 CTX validate 退出 0。范围限 GPUI TestWindow 和无界面示例，未做物理原生验收 |
| P0-02 | Transfer public GPUI regression：为 item row 和 move button 增加稳定 debug selector，移除 260px/38px/固定按钮坐标假设，使用实际 bounds 派发点击和判断选中绘制 | `✅ 已完成` | `2026-12-13 00:11:49 +08:00` | RED 先因缺少 row selector 失败；修复后 `cargo test -p liora-components --test transfer_dispatch` 1 passed；rustfmt、`git diff --check`、CTX validate 通过；独立 Rust review `APPROVE`；commit `c42b15e7` 已正常快进推送。Pinned toolchain 未安装 cargo-clippy；stable Clippy 触发 `liora-core` 两个既有 lint，未改 suppression、不据此阻断 scoped 回归。仅 GPUI TestWindow 证据，不是物理 native 验收 |
| P0-03 | Statistic/Kbd/Layout native full30 失败诊断：分析 `outer keycap not unambiguous`，不重跑旧 observer，不把 observer 失败归咎产品 | `✅ 已完成` | `2026-12-13 00:35:00 +08:00` | 只读诊断已记录：冻结 Gallery `KbdBasic` 捕获失败为 `AssertionError(('outer keycap not unambiguous', []))`；该截图的源码边框色 `(224,224,230)` 在 keycap 外沿可见，但被 4 个互不连接的精确色直线段表示（上/下各 27px、左/右各 17px），圆角过渡没有精确边框色连接。旧 `keycap_box` 要求单个精确色连通分量同时包围文本且满足周长门槛，故此冻结捕获的候选集合必为空；这是 observer 对该渲染的判据不适配，不构成 Kbd 产品缺陷证据。边框 token 来源 `crates/liora-theme/src/lib.rs:359-363`；渲染以 GPUI 分开的背景 quad、continuation/子内容和透明填充边框 quad 顺序绘制 `third_party/gpui/crates/gpui/src/style.rs:713-755`；锁定 GPUI fork `743b465820bdfbea7a8105c98ef3dce9d12f01b6`，vendor/style/shader 与 frozen manifest SHA 相符。失败绑定与截图：`/tmp/ld-displays-20261212T053926-2697780/evidence/gallery-displays-Kbd-1568-light-KbdBasic.json`、`/tmp/ld-displays-20261212T053926-2697780/evidence/gallery-displays-Kbd-1568-light-KbdBasic.png`（SHA `d34ced32909e45eb2e1966c7fb5c6cf80a86ef0364f7d3351be47d798a627859`）；旧判据 `display_observer.py:272-276`。未重跑 observer；未修改产品/observer；后续对照 Gallery 和 Docs 的 1568 浅色 KbdBasic 捕获，确认两应用中 ⌘K、Ctrl、Esc 的四段精确色边缘每键共 88px，合计仍低于 112px 门槛。历史回放证据见 `/home/neo/liora-claude-reaudit-20261208/kbd-observer-only-mx1296mX/replay-receipt.json`。附录 F 的 raster3 联合验收为 FAILED，后续 P0-04/P0-05 的独立结果见附录 M。原 run summary：`/home/neo/liora-claude-reaudit-20261208/native-displays-full30-prepared-txgk90dq/displays-20261212T053926-2697780-summary.json` |
| P0-04 | Statistic/Kbd/Layout 新 observer 合同与一次完整双应用运行 | `✅ 已完成` | `2026-12-14 18:28:43 +08:00` | Linux 私有显示运行 `displays-20261214T182051-1110349` 同轮 Gallery、Docs 各 15/15 PASS，应用和严格清理均退出 0。见附录 M 的联合收据 |
| P0-05 | 全 30 场景结果分项入账，明确 Statistic、Kbd、Layout 每个场景的通过、失败和未执行状态 | `✅ 已完成` | `2026-12-14 18:30:55 +08:00` | 附录 M 独立核对 30 PASS、0 FAILED、0 NOT_EXECUTED。前轮 15/1/14 与附录 C–F 各轮账目分别保留 |

## P1 控件行为与集成覆盖

| ID | 工作项与验收明细 | 状态 | 完成时间 | 完成条件 |
|---|---|---|---|---|
| P1-01 | Input 与 Textarea：focus owner、logical-line selection、wrapped caret、Enter/Backspace、IME、焦点恢复和重绘后 caret | `🔄 正在做` | `—` | 用户要求“继续 下一批”后已复现并修复 rejected deletion anchor：RED 实际 `Xd` 而预期 `X`；共享事务路径与四组 Textarea dispatch GREEN，另补八组 Input filter/选区/callback/no-op dispatch；bounded 交付进度见 P1-01a 与 Appendix G；完整 IME、物理 native、平台证据仍未关闭；P0-04/P0-05 未验收不伪关闭 |
| P1-01a | Input/Textarea rejected Backspace/Delete 保持选区锚点，补真实 dispatch 与回调次数回归 | `✅ 已完成` | `2026-12-13 15:55:06 +08:00` | 两条真实 dispatch 回归共 12 组；恢复旧删除逻辑后两条均 RED，再精确恢复已审查 SHA 后 2 PASS；最终组件 1089/0/1、工作区 1627/0/5、all-target check 0；文件行覆盖（含测试）Input 84.75%、Textarea 97.95%；独立 code/security review 无新增阻塞，专用 Rust/Clippy gate 环境阻塞另列；证据 `/tmp/liora-input-rejection-20261213/`，详见 Appendix G；不替代 P1-01 完整验收 |
| P1-02 | NavigationMenu：横向、纵向、折叠、名称、current、expanded、键盘和同一 popup 主题更新 | `🔄 正在做` | `—` | P1-01a 已以 `3fa4eef7` 正常快进推送后开始本批；正常 profile baseline 六条测试 PASS（含横向/纵向/折叠真实 dispatch），证据 `/tmp/liora-navigation-reverify-20261213-5d713yts/baseline.log`；held-key 三模式覆盖与独立 review 已完成，详见 P1-02a/Appendix H；commit `36c2b3bb` 的 scoped native pass 不能替代剩余边界。2026-12-20 的 fresh source-bound Gallery+Docs native candidate 基于 `38a29296b17027df86e6efa26d6bce655df1482d` 构建，实际 ELF SHA-256 为 Gallery `810d0411d1385e57b44b96d941ca882c10bb58f8c1e69bf97710579a576c7e8b`、Docs `ad70a32f006bae39dd41f3db5136c44ccf3ac6afe178d88412ea79fface256c`，且 25,235 个 build-source 文件在启动前后均一致。r1 保留失败：runner/strict=1/1，两个 app 正常退出 0；Tab 循环未到达 header `亮色` radio，循环重复，故不作主题验收。r2 为唯一 corrected rerun（无第三轮）：authorized private OS appearance Light/Dark/Light route、横向/纵向/折叠实际 callers reached, source guard before/after=25,235/25,235,两个 app 正常退出 0，但 runner/strict=1/1；Docs collapsed 后下一 popup phase 未先用既有 sanctioned navigation helper 重置/重新暴露 viewport，`水平模式` visibility assertion 失败。失败收据、identity/ELF/source bindings、截图及诊断均保留于 `/home/neo/liora-p102-acceptance-evidence-20261220/p102-navigation-r1*`、`p102-navigation-r2*` 与 `p102-failure-summary.json`；只移除了 disposable `/tmp/liora-p102-acceptance-20261220.Rh87UY`，cleanup exit 0。后续 observer-r2 静态 wiring 已证明 scenario/observer/common/launcher 均可指向 r2、18 个候选绑定可复核，但旧 native_x11 source-root 绑定依赖已清理 worktree，故候选未 independently READY；reviewer 未批准，不再重试，`p102-next-prep` 已移除并记录于 cleanup.log。未改生产或 Rust 测试代码，未宣称 native/AT/平台完成；P1-02/COMP-075 原有 native、主题、完整名称/current/expanded、读屏、IME、HiDPI、多屏及跨平台边界仍开放；下一 canonical item Timer |
| P1-02a | NavigationMenu：跨焦点 held Space 取消、同名异 ID 归属与 fallible fixture | `✅ 已完成` | `2026-12-13 16:08:33 +08:00` | 三模式新增测试首次即 PASS，无产品 bug 定论/无产品逻辑改动；scoped 7 PASS，工作区 1628 PASS/0 FAILED/5 ignored，all-target check 0；独立 code review APPROVE，rustfmt/CTX/diff/unchecked-exit scan 通过；证据 `/tmp/liora-navigation-reverify-20261213-5d713yts/` 与 Appendix H；不替代 P1-02 完整验收 |
| P1-03 | Timer：Start/Pause/Resume/Reset、真实倒计时、disabled Start、Tab、Reset Enter 后重启 | `🔄 正在做` | `2026-12-20 14:44:42 +08:00` | NavigationMenu bounded 测试已以 `0a20d649` 正常快进推送；共享 Gallery/Docs ControlledTimer caller 完成态禁用与 Reset 后重新启用的真实 dispatch 已补齐，P1-03a/Appendix I 记录验证与独立 review。补核原始 Timer native seam（未重跑 harness）：`theme-ci-20261208T205011-3785127` 的 Gallery/Docs receipts 与 `native-scope-receipt.json` 均 launcher/runner/strict=0；两应用真实 `Deploy window` 倒计时到 `0.0 s`（running=false），disabled toggle 被 Tab 跳过，Reset 回到 `10.0 s`，Enter/Space/Pause/Resume/Reset 后真实 native label 与像素 transition 记录，完成后重启恢复倒计时；绑定 ELF Gallery `4269ffff2ad61342cabca8153d1558964924300fc6692aafdc81165d47a1d05b`、Docs `16df88ad9133da162ebf8b39af95c0b287ce3a8004142829018ade993c748eeb`，source root `/home/neo/liora-sdk-readme-400.fq29El/repo`，Timer production 与 Gallery caller hashes 与当前树一致，Docs caller 仅 cfg(test) 后续变更。证据 `/home/neo/liora-navigation-theme-c1.0SGPZu/native-run-theme-ci-20261208T205011-3785127/evidence/`、`/home/neo/liora-claude-reaudit-20261208/scope-gap-theme-ci-20261208T205011-3785127/native-scope-receipt.json`。此为 Linux scoped bounded pass，不替代 human visual/spoken screen reader、IME、Windows/macOS、HiDPI、多屏及 conservative viewport/theme reflow 边界；P1-03 仍不伪关闭，下一批 Collapse/Slider |
| P1-03a | Timer 共享 caller：初始完成态禁用 Tab 跳过，Reset 后重新键盘 Start/Pause 与 focus/callback 次数 | `✅ 已完成` | `2026-12-13 16:19 +08:00` | 新测试首次 GREEN；Gallery 3 PASS、Docs/check_snippets 的共享副本合计 12 PASS，工作区 1633/0/5，all-target check 0；独立 code review APPROVE，rustfmt/CTX/diff/unchecked-exit scan 通过；证据 `/tmp/liora-timer-reverify-20261213-tu8fp4ea/` 与 Appendix I；仅 test-only，不代表真实等待归零/native 验收 |
| P1-04 | Collapse 与 Slider：键盘 role/value、Tab stop、disabled pointer/keyboard、跨 slider drag、motion 和 focus | `🔄 正在做` | `—` | 当前基线 23 PASS；补 accordion 正文移除后焦点、Slider 漏失 release 取消边界，结果入 Appendix J；完整 native/motion/平台未关闭 |
| P1-04a | Collapse 正文移除后的 Tab/focus 回归与 Slider 漏失 release 取消修复 | `✅ 已完成` | `2026-12-13 16:36:34 +08:00` | scoped 25 PASS、workspace 1635/0/5、all-target 0；general/security source review 无阻塞；两个 mutant RED、精确恢复后 GREEN，见 Appendix J；完整 P1-04 不关闭 |
| P1-05 | ButtonGroup、Divider、Kbd、Statistic：真实渲染、颜色、尺寸、布局、窄窗口和主题切换 | `🔄 正在做` | `—` | ButtonGroup Gallery 交互与 Divider metadata baseline 复用精确源码对应的已过 workspace；新增 Divider GPUI painted-quad 矩阵，见 P1-05a/Appendix K；附录 M 已通过 Linux 双应用 Kbd、Statistic 和 Layout 中的 Divider 场景。ButtonGroup 原生渲染及其余平台边界仍开放 |
| P1-05a | Divider：真实绘制的宽/窄容器、主题往返、线段/标签尺寸与 noninteractive focus traversal | `✅ 已完成` | `2026-12-13 16:50:34 +08:00` | 1 integration method/6 width-theme states PASS，2 negative mutants RED、精确恢复 GREEN，workspace 1636/0/5、all-target 0、独立 code review APPROVE；仅 scoped GPUI TestWindow，不改产品逻辑，见 Appendix K |
| P1-06 | 所有 `SCOPED_TESTS_PASS_NATIVE_PENDING` 控件逐项补 caller、状态、焦点、pointer 和禁用路径 | `🔄 正在做` | `—` | 从 CheckboxGroup/RadioGroup public renderer selected/disabled、调用方 paint/真实选择回调和 focus transfer 开始；各组件 native/平台完整行仍开放 |
| P1-06a | CheckboxGroup/RadioGroup：三布局 public option metadata、调用方绘制与选择/禁用/focus transfer | `✅ 已完成` | `2026-12-13 19:02:00 +08:00` | 1 integration method 覆盖 Checkbox/Radio × vertical/horizontal/button；enabled/disabled 两实例、duplicate labels、实测 selector click、selected/disabled/index/label metadata、caller-owned painted quad、callback payload/count 与 Tab focus transfer；4 metadata mutants 全部 RED、精确恢复 GREEN；workspace 1637/0/5、all-target check 0；证据 `/tmp/liora-group-renderers-20261213-5dotstfn/`。`e831a14c` 已推送至修复分支 `fix/command-palette-group-renderers-20261214`，未推送至 main。Radio 正向 focused 语义待澄清，本批不制定新策略；完整 native/平台/读屏/IME 不关闭 |
| P1-06b | Segmented 双实例选择、焦点与回调隔离 | `✅ 已完成` | `2026-12-14 18:41:43 +08:00` | `crates/liora-components/tests/segmented_dispatch.rs` 在 GPUI TestWindow 中按实测标签位置点击，覆盖默认 ID、重复标签、重复点击和禁用项，核对选中背景、Tab/Enter/Shift+Tab 焦点轮廓及回调归属、值和次数。集成测试 1 项、模块测试 6 项通过，独立复审通过。证据 `/home/neo/liora-claude-reaudit-20261208/segmented-dispatch-20261214.F22PyVlj/reviewed.tsv`。 |
| P1-07 | 所有 `NOT_REVERIFIED` 控件逐项建立最小真实行为 seam | `⬜ 未做` | `—` | Appendix A 中基线为 `NOT_REVERIFIED` 的每个控件行不得只依赖旧报告、源码字符串或 compile-only |
| P1-08 | Gallery 与 Docs 双入口一致性：每个已纳入控件确认注册、页面、snippet 和实际构造路径 | `🔄 正在做` | `—` | 本轮已通过全量 Gallery library 测试 95 项、Docs 主程序测试 129 项及全部 snippet 测试 12 项；这证明已注册路径可编译/现有测试通过，不证明 140 项逐控件注册齐全。Appendix A 每行入口核对仍未完成 |
| P1-09 | 多实例与默认 ID：重复组件、列表重排、卸载后旧 hit target、跨窗口事件 ownership | `⬜ 未做` | `—` | 使用实际 public dispatch，不能只检查生成字符串 |
| P1-10 | 空值、禁用、加载、错误、重复点击、回调次数和回调参数矩阵 | `⬜ 未做` | `—` | 每个控件至少覆盖其公开状态分支并保存失败证据 |

### P1-08 已完成子项 — Docs 示例编译入口

| ID | 工作项与验收明细 | 状态 | 完成时间 | 证据与边界 |
|---|---|---|---|---|
| P1-08a | Docs 页面代码示例：补齐编译入口，页面引用必须能找到实际源文件，禁止遗漏示例绕过编译检查 | `✅ 已完成` | `2026-12-25` | `apps/liora-docs/src/bin/check_snippets.rs` 补入 Badge visibility、Icon libraries、Menu actions、StatusBar advanced、SelectableTextGroup 五项。436 个 snippet 文件由 435 个直接模块与共享 Timer controls 覆盖；427 个页面源引用均能找到文件，Grid 使用 loader 明确映射的 Gallery 源码。`cargo check -p liora-docs --bin check_snippets --locked --offline` 退出 0。只完成源文件与编译入口核对，不关闭所有组件实际构造和原生行为验收 |
| P1-08b | Docs 页面源码与共享 Gallery 示例名称静态核对：页面引用有加载入口、示例名称有 Docs 或 Gallery 注册项，不允许缺失项被忽略 | `✅ 已完成` | `2026-12-25` | 436 个页面源码引用均有 loader key；427 个实际 Demo 名称均在 Docs 或共享 Gallery 中有入口。Architecture 的 `...` 是文档语法占位示例，单独排除，不是待实现控件。此为静态核对，不证明逐项已在真实窗口显示 |
| P1-08c | Docs 页面文件与注册项静态核对：页面有 include_str 常量和 DOC_PAGES 条目，不允许漏页 | `✅ 已完成` | `2026-12-25` | 144 个 `content/pages/*.md` 文件与 144 个 `include_str!` 常量一一对应；这些常量全部进入 `DOC_PAGES`，另有外部 Release Candidate 页面。未发现漏页，未改产品注册。侧栏由 DOC_PAGES 索引生成；现有搜索、分组测试另行验证，不把静态文件核对作为永久接线测试或真实窗口验收 |

### P2-03 已完成子项 — AreaChart 回归错误处理

- `✅ 已完成`（2026-12-25）：`public_area_chart_tooltip_tracks_data_mode_and_removal` 显式检查辅助函数的 Result；四次宿主更新在辅助函数内通过 `?` 传播错误，实测 bounds 缺失返回明确错误，移除未使用坐标。前轮直接让 `#[gpui::test]` 函数返回 Result 仍产生未处理结果警告，本轮修正，数据更新、模式切换、卸载后的 tooltip 断言全部保留。该测试属于此前用户 WIP，清理保留在工作区，不代表整个 P2-03 完成。

### P2-01 已完成子项 — 组件测试警告

- 清理 Grid 测试未使用的 AppContext 导入和 Dialog 测试五个无效 `mut`；不加 suppression、不改变运行行为。组件 all-target 编译最终结果见本批验证记录；workspace 未使用依赖和其他库警告仍未清完，P2-01 总项保持开放。

- 原生恢复补查：完整双应用 owned-display harness 仍不可用；但仓库自带的单应用隔离主题场景可运行。本轮未启动真实桌面，所有运行均由脚本创建独立 D-Bus、HOME/XDG、KWin/Xwayland 和进程组。

### P1-13 已完成子项 — Linux 隔离系统主题场景

### 本批收尾验证 — 2026-12-25

- `cargo fmt --all --check`：通过。
- `cargo test -p liora-components --lib public_area_chart_tooltip_tracks_data_mode_and_removal --locked --offline`：1 passed；覆盖数据更新、Stacked/Overlay 模式切换和卸载后的 tooltip 清理。
- `cargo test -p liora-docs --bin liora-docs docs_nav_menu_items --locked --offline`：2 passed；覆盖 Docs 侧栏搜索过滤和按分类/阅读顺序分组。
- `cargo check -p liora-components --all-targets --locked --offline`：退出 0。Grid 的未使用 `AppContext` 和 Dialog 五个无效 `mut` 已清理；workspace 仍有 39 个既有 unused workspace dependency warnings，未扩大清理范围。
- `python scripts/context_bootstrap.py validate --root .` 与 `git diff --check -- . ':(exclude).omx'`：通过。
- 本批新增/整理的 Docs 清单和注册测试已提交 `b685caa5f7`。AreaChart 回归和组件 warning 清理涉及此前用户 WIP 的文件，未把用户新增测试整体提交；工作区其他 WIP、原生双应用验收、真实读屏、IME、跨平台、严格 Clippy 和发布流程仍开放。

| ID | 工作项与验收明细 | 状态 | 完成时间 | 证据与边界 |
|---|---|---|---|---|
| P1-13a | Linux 原生系统主题：启动读取、SettingChanged、窗口关闭后重开、反向切换及固定主题 | `✅ 已完成` | `2026-12-25` | 使用仓库 `scripts/system_appearance_native.py` 与 `liora-gallery` 的 `system_appearance_native_smoke`，独立 D-Bus/HOME/XDG/KWin/Xwayland，软件 Vulkan；`system`、`early-light`、`read-race`、`fixed-dark`、`fixed-light` 五个正向场景均 exit 0 且输出 PASS，固定 Light 缺失 SettingChanged 的负控件 exit 101 并输出预期 timeout/PASS negative control。联合收据 `/tmp/liora-native-appearance-20261225.7UnqMf/combined-receipt.json`。范围仅单应用主题同步与窗口生命周期；不关闭 Gallery+Docs 双应用、读屏、人工视觉或跨平台验收 |

## P1 动效、主题和可访问性

| ID | 工作项与验收明细 | 状态 | 完成时间 | 完成条件 |
|---|---|---|---|---|
| P1-11 | 全控件 motion inventory：timer/wake 清理、卸载、重绘、状态切换、中断动画 | `⬜ 未做` | `—` | 每个动画控件有真实状态变化证据，不用 source-string 自证 |
| P1-12 | reduced-motion：Spinner、Skeleton、Carousel、Collapse、Slider、Tooltip 等逐项验证 | `⬜ 未做` | `—` | 确认跳过或缩短动画、无无效刷新、保留最终状态 |
| P1-13 | Light/Dark/System 主题：已打开 popup、保留 entity、浮层、字体和颜色自然刷新 | `⬜ 未做` | `—` | 真实 Config/theme 变化，不直接改应用私有状态伪造结果 |
| P1-14 | 键盘与无障碍：Tab/Shift+Tab、Enter/Space、方向键、Home/End/Escape、role/name/value/current/expanded | `⬜ 未做` | `—` | 元数据导出与真实读屏发声分开记录，不能混算 |
| P1-15 | 真实 IME 与焦点：Linux XIM/Wayland、Windows/macOS IME、composition、candidate window、焦点恢复 | `⬜ 未做` | `—` | 按平台分别记录实际证据，不以 TestWindow 替代 |
| P1-16 | HiDPI、窗口缩放、窄窗口、最大最小、多显示器和逻辑/物理尺寸 | `⬜ 未做` | `—` | 每个平台和显示后端分别记录，不能把 2x GPUI 测试当硬件验收 |

## P2 工具、依赖和质量

| ID | 工作项与验收明细 | 状态 | 完成时间 | 完成条件 |
|---|---|---|---|---|
| P2-01 | strict Clippy 与既有 warning debt：逐项区分既有问题和新改动，不添加 suppression | `⬜ 未做` | `—` | 记录 warning 来源、修复或明确保留理由 |
| P2-02 | 清理 source-string self-tests、marker/count-only assertions 和无效接线断言 | `⬜ 未做` | `—` | 用真实行为 seam 替代，无法替代时删除并保留历史证据 |
| P2-03 | 现有测试 unchecked `unwrap`/`expect`/`panic` 清理 | `⬜ 未做` | `—` | 触碰范围内全部改为显式错误处理，不用 lint suppression |
| P2-04 | 依赖 advisory 与兼容升级：剩余 parser advisory、HTTP/platform migration 和锁文件边界 | `⬜ 未做` | `—` | 每个升级单独验证 registry、兼容性、focused tests 和 lock diff |
| P2-05 | QR 依赖升级 hold：复现 actual SDK 四码 tiled decode RED，定位 rqrr grouping/association 根因 | `⬜ 未做` | `—` | 在完整正确修复前不得提交升级，不吞错、不返回部分成功冒充完整成功 |
| P2-06 | Updater、Tray、Packager、Installer：真实状态保留、回收、内容、权限、校验和安全流程 | `🔄 正在做` | `—` | 本轮 Packager/Updater/Tray library 67 项通过、xtask package 18 项通过，runtime verifier/进程/安装器工具测试 40 通过、1 跳过；真实窗口、系统安装/卸载、权限和托盘状态验收未执行。隔离 native harness 路径 `/home/neo/liora-lifecycle-harness.eFEWBD` 当前不存在，恢复后继续；不得执行签名、公证或信任变更 |
| P2-07 | 全 SDK coverage：建立真实 coverage baseline，分别报告核心/public/一般代码，不把局部 80% 写成 whole-SDK 80% | `⬜ 未做` | `—` | 生成可复核报告并记录排除项和原因 |
| P2-08 | 文档和 snippet：每个公开 API、状态、依赖、交互边界与实际实现一致 | `⬜ 未做` | `—` | Docs `check_snippets` 和文档审查通过，避免只改文案掩盖功能缺口 |

## 暂停与保护项

暂停项逐项记录见 Appendix B；暂停、低优先级或受保护均不等于完成，也不计入本期已完成工作

## Appendix A — 140 个控件逐项剩余验收清单

每行是独立工作项；本表的状态指“本期剩余复验/闭环”，不是控件历史上从未测试基线列逐项保留复验矩阵中的原状态；已通过的 scoped 测试只记录为证据，不自动关闭剩余边界完成时间仅在该行验收实际通过后填写

清单生成基线：`/home/neo/liora-claude-reaudit-20261208/reverification-matrix.json`；组件数 `140`；按 `feature` 去重后 `140``⬜ 未做` 表示该行剩余工作尚未开始，`🔄 正在做` 只用于已实际启动且有证据的该行，`✅ 已完成` 只用于该行验收通过；暂停项用 `⏸️ 暂停`，不算完成

| ID | 控件 | 本期剩余工作 | 状态 | 完成时间 | 现有证据 | 下一步 / 该行完成条件 |
|---|---|---|---|---|---|---|
| `COMP-001` | `accessible` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/accessible.rs` | 为 `accessible` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-002` | `accordion` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/accordion-current-20261209-r1/command.json` (9 tests, exit 0); historical commit `ac351bb9c738` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch15-Accordion/main-publication.json`; source `crates/liora-components/src/accordion.rs` | 为 `accordion` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-003` | `affix` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `e1764d9af6b7` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch16-Affix/main-publication.json`; source `crates/liora-components/src/affix.rs` | 为 `affix` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-004` | `alert` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 3 named test(s): `alert::tests::pointer_close_dispatches_once_without_hiding_or_bubbling`, `alert::tests::keyboard_close_dispatches_once_without_hiding_or_bubbling` …; Pointer and keyboard close routing, sibling traversal; native acceptance not claimed; source `crates/liora-components/src/alert.rs` | 为 `alert` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-005` | `anchor` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 2 named test(s): `anchor::tests::removed_target_cannot_scroll_retained_anchor`, `anchor::tests::keyboard_enter_scrolls_to_painted_target_after_redraw`; Removed target and keyboard scrolling to painted target, prior nested Gallery regression; native acceptance not claimed; source `crates/liora-components/src/anchor.rs` | 为 `anchor` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-006` | `area_chart` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/area_chart.rs` | 为 `area_chart` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-007` | `autocomplete` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 8 named test(s): `autocomplete::tests::autocomplete_releases_after_window_removal`, `autocomplete::tests::selection_callback_can_read_and_update_its_autocomplete` …; Closed and opted-out Escape propagation, active dismissal and retained focus; native acceptance not claimed; source `crates/liora-components/src/autocomplete.rs` | 为 `autocomplete` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-008` | `avatar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/avatar.rs` | 为 `avatar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-009` | `backtop` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; source `crates/liora-components/src/backtop.rs` | 为 `backtop` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-010` | `badge` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `bc74544b6a7e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch20-Badge/main-publication.json`; source `crates/liora-components/src/badge.rs` | 为 `badge` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-011` | `bar_chart` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/bar_chart.rs` | 为 `bar_chart` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-012` | `breadcrumb` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/breadcrumb-calendar-restored-ecw6m7yb/summary.json`; historical commit `2d02eb4c0e3d` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch18-Breadcrumb/main-publication.json`; source `crates/liora-components/src/breadcrumb.rs` | 为 `breadcrumb` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-013` | `button` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (15 tests, exit 0); historical commit `0fddba9dca26` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch4-CopyButton/main-publication.json`; source `crates/liora-components/src/button.rs` | 为 `button` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-014` | `button_group` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | Gallery `actual_group_demo_dispatches_once_skips_delete_and_retains_focus`：1 passed，覆盖真实 Gallery 构造、Tab/Shift+Tab、Enter/Space、重复 key-up、鼠标按下/抬起、禁用 Delete、焦点保持和回调次数；Docs `check_snippets docs_button_group_dispatches_enabled_actions_and_ignores_disabled_delete`：1 passed，覆盖 Docs snippet 的真实键盘、鼠标、启用按钮回调和禁用 Delete；该命令同时编译 check_snippets 全部 snippet 模块。旧 receipt `/home/neo/liora-claude-reaudit-20261208/button-group-border-fix-owlcijbt/result.json` 保留。 | 仍需真实 native 渲染、主题刷新、读屏、IME、HiDPI、Windows/macOS 与多显示器证据；本轮不关闭完整组件边界 |
| `COMP-015` | `calendar` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; historical commit `74be0cde580e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch19-Calendar/main-publication.json`; source `crates/liora-components/src/calendar.rs` | 为 `calendar` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-016` | `candidate_bar` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | SDK4+Gallery1+Docs shared snippet1 actual tests PASS, modifier-guard mutant killed and exact restored test PASS; no paired na; focused receipt `/home/neo/liora-claude-reaudit-20261208/candidate-bar-final-batch-bpdok4ni/summary.json` (5 tests, exit 0); historical commit `935132b6c636` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch23-NextSourceGap/main-publication.json`; source `crates/liora-components/src/candidate_bar.rs` | 为 `candidate_bar` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-017` | `candlestick_chart` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/candlestick_chart.rs` | 为 `candlestick_chart` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-018` | `card` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/card.rs` | 为 `card` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-019` | `carousel` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/toggle-carousel-current-20261209-r1/command.json` (18 tests, exit 0); source `crates/liora-components/src/carousel.rs` | 为 `carousel` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-020` | `cascader` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; source `crates/liora-components/src/cascader.rs` | 为 `cascader` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-021` | `chart` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/chart.rs` | 为 `chart` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-022` | `chart_scale` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/chart_scale.rs` | 为 `chart_scale` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-023` | `chart_shape` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/chart_shape.rs` | 为 `chart_shape` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-024` | `checkbox` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (6 tests, exit 0); historical commit `35b850f37b9e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch21-ThemeV2/main-publication.json`; source `crates/liora-components/src/checkbox.rs` | 为 `checkbox` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-025` | `checkbox_group` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | `cargo test -p liora-components --test group_renderers --locked --offline`：1 passed，覆盖 Checkbox/Radio 两种组、vertical/horizontal/button 三种布局、重复标签、选中/禁用实例、caller-owned option paint、点击回调和焦点转移；Gallery `cargo test -p liora-gallery --lib form_controls_demo:: --locked --offline`：3 passed，覆盖实际 `city_checkbox_group` 工厂的键盘切换和回调次数；Docs `cargo check -p liora-docs --bin check_snippets --locked --offline`：退出 0，覆盖选择组 snippet 编译。旧 receipt `/home/neo/liora-claude-reaudit-20261208/selection-controls-20261209T012438/receipt.json` 保留 | bounded GPUI 与调用方 seam 已补齐，但完整 native/平台、读屏/IME 与 Docs 真实交互仍未完成 |
| `COMP-026` | `clipboard` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/clipboard.rs` | 为 `clipboard` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-027` | `code_block` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | diagnostic `/home/neo/liora-claude-reaudit-20261208/codeblock-layout-diagnostic/RESULT.md`; focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; source `crates/liora-components/src/code_block.rs` | 保留 geometry 与 Docs integration 证据；补 Gallery/Docs 完整 native 内容/布局场景及平台边界，不把几何单测当完整 native 验收 |
| `COMP-028` | `code_editor` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/code_editor.rs` | 为 `code_editor` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-029` | `col` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/col.rs` | 为 `col` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-030` | `collapse` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | directory: `/home/neo/liora-claude-reaudit-20261208/collapse-keyboard-r1`; native: `/home/neo/liora-claude-reaudit-20261208/controls-current-final-r2/r5-final-main-native-verification.json`; focused receipt `/home/neo/liora-claude-reaudit-20261208/slider-keyboard-r1/combined-command.json` (7 tests, exit 0); source `crates/liora-components/src/collapse.rs` | 以 bounded Linux native pass 为基线，补完键盘/焦点、disabled、motion/reduced-motion 和跨平台剩余边界 |
| `COMP-031` | `color_picker` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 9 named test(s): `color_picker::interaction_tests::escape_closes_pointer_opened_picker_without_emitting_change`, `color_picker::tests::alpha_slider_renders_checkerboard_under_transparent_color` …; Focus, dismissal, Escape ownership, preset and color surfaces; native acceptance not claimed; source `crates/liora-components/src/color_picker.rs` | 为 `color_picker` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-032` | `command_palette` | 独立审查建议的最小 regression 加强：初始化不重复注册 binding；断言打开状态、Up 反向导航和 callback command ID | `✅ 已完成` | `2026-12-12 21:31:02 +08:00` | 修改后 `crates/liora-components/tests/palette_dispatch.rs` focused test 1 passed；独立 code review `APPROVE`；receipt `/home/neo/liora-claude-reaudit-20261208/status-controls-1a1QgcnO/palette_dispatch-reviewed.log` | P0-01 proposal 已闭环；仍需按 P1-06/P1-08—P1-16 补组件完整状态、native、平台、IME 与读屏边界；本行不扩大为物理 native 验收 |
| `COMP-033` | `composer` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/composer.rs` | 为 `composer` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-034` | `container` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/container.rs` | 为 `container` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-035` | `copy_button` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (4 tests, exit 0); historical commit `0fddba9dca26` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch4-CopyButton/main-publication.json`; source `crates/liora-components/src/copy_button.rs` | 为 `copy_button` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-036` | `date_picker` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `f80177820913` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch33-DatePickerV3/main-publication.json`; source `crates/liora-components/src/date_picker.rs` | 为 `date_picker` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-037` | `date_time_picker` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/timepicker-upload-current-20261209-r1/command.json` (6 tests, exit 0); historical commit `35b850f37b9e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch21-ThemeV2/main-publication.json`; source `crates/liora-components/src/date_time_picker.rs` | 为 `date_time_picker` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-038` | `descriptions` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `b2ceb52c5e72` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch50-DescriptionsRowCapacity/main-publication.json`; source `crates/liora-components/src/descriptions.rs` | 为 `descriptions` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-039` | `dialog` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `c328f7b0bdcb` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch37-Overlay/main-publication.json`; source `crates/liora-components/src/dialog.rs` | 为 `dialog` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-040` | `diff_view` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `037dc3d6b12e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch32-DiffSpinner/main-publication.json`; source `crates/liora-components/src/diff_view.rs` | 为 `diff_view` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-041` | `divider` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/static-transfer-r1/checks.json`; source `crates/liora-components/src/divider.rs` | 附录 K 的 GPUI 绘制矩阵和附录 M 的 Linux 双应用 LayoutDivider 五变体均通过。仍需补齐其余前景、裁剪、HiDPI 与平台边界 |
| `COMP-042` | `dock_layout` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/dock_layout.rs` | 为 `dock_layout` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-043` | `draggable` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/draggable.rs` | 为 `draggable` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-044` | `drawer` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `c328f7b0bdcb` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch37-Overlay/main-publication.json`; source `crates/liora-components/src/drawer.rs` | 为 `drawer` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-045` | `dropdown` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 14 named test(s): `dropdown::disabled_item_tests::dropdown_disabled_item_is_inert_and_navigation_skips_it`, `dropdown::interaction_tests::dropdown_button_disabling_open_menu_or_armed_row_blocks_old_command` …; Menu focus, keyboard and pointer activation, long menus, split primary and arrow via Popover; native acceptance not claimed; source `crates/liora-components/src/dropdow | 为 `dropdown` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-046` | `dropdown_button` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (1 tests, exit 0); source `crates/liora-components/src/dropdown_button.rs` | 为 `dropdown_button` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-047` | `empty` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/calendar-hover-empty-integrated-l7suxnrd/summary.json`; historical commit `885b1456ee1b` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch49-EmptyThemeSnapshot/main-publication.json`; source `crates/liora-components/src/empty.rs` | 为 `empty` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-048` | `find_bar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/find_bar.rs` | 为 `find_bar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-049` | `flex` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/flex.rs` | 为 `flex` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-050` | `focus_trap` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/focus_trap.rs` | 为 `focus_trap` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-051` | `form` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `f5af8dd4df79` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch51-FormPublicDocs/main-publication.json`; source `crates/liora-components/src/form.rs` | 为 `form` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-052` | `grid` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/grid.rs` | 为 `grid` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-053` | `group_box` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/group_box.rs` | 为 `group_box` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-054` | `heat_bar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `d17e58757735` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch44-HeatBarLabelAlignment/main-publication.json`; source `crates/liora-components/src/heat_bar.rs` | 为 `heat_bar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-055` | `highlighted_text` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/highlighted_text.rs` | 为 `highlighted_text` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-056` | `horizontal_list` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `e84c5fbadad2` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch38-HorizontalListV2/main-publication.json`; source `crates/liora-components/src/horizontal_list.rs` | 为 `horizontal_list` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-057` | `hover_card` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/calendar-hover-empty-integrated-l7suxnrd/summary.json`; source `crates/liora-components/src/hover_card.rs` | 为 `hover_card` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-058` | `image` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/image.rs` | 为 `image` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-059` | `input` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | directory: `/home/neo/liora-claude-reaudit-20261208/textarea-navigation-20261209T012914`; native: textarea-ci-20261209T031128-2862652 SCOPED_PASS; publication: 28d0f7b7fc7542f0b2f65a4fd1afd0d1fe97df5b; tests: `60 mixed methods, including36 Input/Textarea/OTP;16 navigation data cases in one method`; source `crates/liora-components/src/input.rs`；P1-01a rejected deletion scoped 修复完成，12 组 dispatch/双 RED mutant/恢复 GREEN，证据见 Appendix G | 按 P1-01/P1-15：实测真实 caller 的 focus owner、logical-line selection、wrapped caret、Enter/Backspace、IME composition 与焦点恢复 |
| `COMP-060` | `input_number` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/button-inputnumber-cleaned-t_jz_n_0/final.json` (5 tests, exit 0); historical commit `ac2469aad6b4` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch6-InputNumber/main-publication.json`; source `crates/liora-components/src/input_number.rs` | 为 `input_number` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-061` | `input_tag` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; historical commit `a95d1b5f26ed` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch22-RuntimeFourFix/main-publication.json`; source `crates/liora-components/src/input_tag.rs` | 为 `input_tag` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-062` | `kbd` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | 附录 M 同轮 Linux 双应用 Kbd 五变体共 10 PASS，历史失败见附录 C–F、M | 仍需验证其他字体环境、HiDPI、读屏与跨平台边界 |
| `COMP-063` | `label` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/label.rs` | 为 `label` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-064` | `layout_helpers` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/layout_helpers.rs` | 为 `layout_helpers` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-065` | `line_chart` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/line-ownership-green-372h6lg3/summary.json`; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/taskc-realhost-q1blda71/summary.json`; historical commit `6f097c37a775` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch39-LinePieRingV2/main-publication.json`; source `crates/liora-components/src/line_chart.rs` | 为 `line_chart` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-066` | `link` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 9 named test(s): `link::tests::disabled_and_destinationless_links_do_not_open_urls`, `link::tests::enter_activation_does_not_reach_parent_key_up_handler` …; Platform URL dispatch, disabled and cancelled input, no browser navigation test; native acceptance not claimed; source `crates/liora-components/src/link.rs` | 为 `link` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-067` | `list` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/list.rs` | 为 `list` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-068` | `loading` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 4 named test(s): `loading::tests::loading_without_text_and_with_empty_text_paints_no_label`, `loading::tests::loading_inline_and_fullscreen_paint_initial_intermediate_and_final_fades` …; Inline and fullscreen fade, mask and label geometry, reduced motion and post-fade frame scheduling; native acceptance not claimed; source `crates/liora-components/src/loading.rs` | 为 `loading` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-069` | `markdown` | 该控件范围暂停，不作为已完成 | `⏸️ 暂停` | `—` | matrix status `PAUSED`; Not independently enumerated yet; source `crates/liora-components/src/markdown.rs` | HOLD-01：保持暂停；除非明确解除暂停，本期不改动；暂停状态不是验收完成 |
| `COMP-070` | `mention` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/mention.rs` | 为 `mention` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-071` | `menu` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/menu.rs` | 为 `menu` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-072` | `message` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/fonts-textarea-message.command.json`; historical commit `699334e2bbef` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch53-MessageThemeBorrow/main-publication.json`; source `crates/liora-components/src/message.rs` | 为 `message` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-073` | `message_box` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `d5953f729105` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch54-MessageBoxDocsConsistency/format-recovery1/main-publication.json`; source `crates/liora-components/src/message_box.rs` | 为 `message_box` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-074` | `motion` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (12 tests, exit 0); source `crates/liora-components/src/motion.rs` | 为 `motion` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-075` | `navigation_menu` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | native record `{'run_id': 'theme-ci-20261208T205011-3785127', 'status': 'DIAGNOSTIC_ONLY_SCOPE_GAP', 'receipt': '/home/neo/liora-claude-reaudit-20261208/scope-gap-theme-ci-20261208T205011-3785127/native-scope-receipt.json', 'case_receipts': ['/home/neo/liora-navigation-theme-c1.0SGPZu/native-run-theme-ci-20261208T205011-3785127/evidence/docs-theme-collapsed-result.json', '/home/neo/liora-navigation-theme-c1.0SGPZu/native-run-theme-ci-20261208T205011-3785127/evidence/docs-theme-horizontal-result.json', '/home/neo/li | P1-02a 跨焦点 held Space/同名异 ID 三模式回归完成，见 Appendix H；仍按 P1-02 补横/纵向、折叠、current/expanded、键盘及已打开 popup 内主题更新的剩余边界，不独立关闭完整组件 |
| `COMP-076` | `notification` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 9 named test(s): `notification::interaction_tests::closing_hovered_window_resumes_notification_lifetime`, `notification::interaction_tests::actual_hover_preserves_remaining_time_without_pausing_siblings` …; Hover timers, independent deadlines, lifetime and keyboard close; native acceptance not claimed; source `crates/liora-components/src/notification.rs` | 为 `notification` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-077` | `operation` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/operation.rs` | 为 `operation` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-078` | `otp_input` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/textarea-current-final-r1/checks.json` (8 tests, exit 0); historical commit `1b584faf979b` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch3-OTP/main-publication.json`; source `crates/liora-components/src/otp_input.rs` | 为 `otp_input` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-079` | `page_header` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 3 named test(s): `page_header::tests::page_header_without_back_callback_is_not_a_tab_stop`, `page_header::sibling_tests::page_header_siblings_have_independent_keyboard_targets` …; Back pointer and key actions, focus traversal and sibling isolation; native acceptance not claimed; source `crates/liora-components/src/page_header.rs` | 为 `page_header` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-080` | `pagination` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; historical commit `35b850f37b9e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch21-ThemeV2/main-publication.json`; source `crates/liora-components/src/pagination.rs` | 为 `pagination` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-081` | `paragraph` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/paragraph.rs` | 为 `paragraph` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-082` | `pdf_reader` | 该控件范围暂停，不作为已完成 | `⏸️ 暂停` | `—` | matrix status `PAUSED`; Not independently enumerated yet; source `crates/liora-components/src/pdf_reader.rs` | HOLD-01：保持暂停；除非明确解除暂停，本期不改动；暂停状态不是验收完成 |
| `COMP-083` | `pie_chart` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `6f097c37a775` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch39-LinePieRingV2/main-publication.json`; source `crates/liora-components/src/pie_chart.rs` | 为 `pie_chart` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-084` | `popconfirm` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/popconfirm-integrated-58rqx933/summary.json` (1 tests, exit 0); historical commit `3ad33adb80d9` receipt `/home/neo/liora-claude-reaudit-20261212/publication-receipt.json`; source `crates/liora-components/src/popconfirm.rs`; new receipt `/tmp/liora-comp084-popconfirm-20261219/` | SDK `cargo test -p liora-components --lib popconfirm --locked --offline`：3 passed；Gallery `cargo test -p liora-gallery --lib popconfirm_demo::gallery_popconfirm_opens_and_cancel_closes_the_real_demo_action --locked --offline`：1 passed，实际 `PopconfirmDemo` 键盘打开/取消并确认关闭；Docs `cargo test -p liora-docs --bin check_snippets docs_basic_popconfirm_opens_and_escape_closes_the_real_snippet_action --locked --offline`：1 passed，实际 `basic_popconfirm` snippet 键盘打开/Escape 关闭；Gallery/Docs targeted compile also passed. COMP-084 remains in progress; these are GPUI TestWindow/caller checks only, not native display, reader, IME, or cross-platform acceptance. Unchanged limits: Windows, macOS, physical IME, spoken screen reader, multi-monitor. |
| `COMP-085` | `popover` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped test listed; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/calendar-hover-empty-integrated-l7suxnrd/summary.json`; historical commit `c328f7b0bdcb` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch37-Overlay/main-publication.json`; source `crates/liora-components/src/popover.rs` | 为 `popover` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-086` | `portal_layer` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/portal_layer.rs` | 为 `portal_layer` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-087` | `preview` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/preview.rs` | 为 `preview` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-088` | `progress` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/textarea-current-final-r1/checks.json` (7 tests, exit 0); historical commit `9f28359eb4d8` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch7-Progress/main-publication.json`; source `crates/liora-components/src/progress.rs` | 为 `progress` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-089` | `qr_code` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | matrix status `SCOPED_SDK_PASS`; Not independently enumerated yet; source `crates/liora-components/src/qr_code.rs` | 按 P2-05：先用真实 SDK 四码 tiled decode 建立 RED 并定位 grouping/association 根因；兼容性完整修复前不升级依赖 |
| `COMP-090` | `radio` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (2 tests, exit 0); source `crates/liora-components/src/radio.rs` | 为 `radio` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-091` | `radio_group` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | 与 `COMP-025` 同一 `group_renderers`：1 passed，覆盖 RadioGroup 三种布局、重复标签、选中/禁用状态、caller-owned option paint、点击回调和焦点转移；Gallery `form_controls_demo::` 3 passed，包含 `city_radio_group` 的方向键选择序列；Docs 全 snippet `cargo check` 退出 0。focused receipt `/home/neo/liora-claude-reaudit-20261208/selection-controls-20261209T012438/receipt.json` 保留 | `focused` 文档与非按钮所有 options 共用 group focus、按钮硬传 false 存在语义歧义，本批不冻结该差异为规范；完整 native/平台、读屏/IME 和 Docs 真实交互仍开放 |
| `COMP-092` | `rate` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/rate-slider-current-20261209-r1/command.json` (9 tests, exit 0); historical commit `e0c9cf955005` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch5-Rate/main-publication.json`; source `crates/liora-components/src/rate.rs` | 为 `rate` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-093` | `result` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/status-controls-1a1QgcnO/publication-receipt.json`; 1 named test(s): `status_controls::result_places_extra_action_below_both_labels_and_removes_it_on_redraw`; Custom icon geometry, title/subtitle/extra layout, pointer and keyboard activation, redraw removal and stale-hit inertness; native acceptance not claimed; source `crates/liora-components/src/result.rs` | 在已发布 Steps/Result focused GPUI 回归外，逐项补 Result 公共状态、平台/读屏/IME 边界；保留与 Steps 分开的结果证据 |
| `COMP-094` | `row` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/row.rs` | 为 `row` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-095` | `scrollable_mask` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `2cd14c4544bc` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch47-ScrollableMaskNativeEdges/recovery1/main-publication.json`; source `crates/liora-components/src/scrollable_mask.rs` | 为 `scrollable_mask` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-096` | `scrollbar` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/textarea-current-final-r1/checks.json` (3 tests, exit 0); source `crates/liora-components/src/scrollbar.rs` | 为 `scrollbar` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-097` | `searchable_list` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/searchable_list.rs` | 为 `searchable_list` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-098` | `segment_ratio_bar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `48fee3f78810` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch42-SegmentRatioLiteralLabels/main-publication.json`; source `crates/liora-components/src/segment_ratio_bar.rs` | 为 `segment_ratio_bar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-099` | `segmented` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | 既有 6 项测试见 `/home/neo/liora-claude-reaudit-20261208/textarea-current-final-r1/checks.json`。双实例公开交互回归见 P1-06b。 | 按 P1-08—P1-16 继续验证 Gallery 和 Docs 原生交互、动效、主题、Windows、macOS、真实输入法、读屏发声、HiDPI 和多显示器。 |
| `COMP-100` | `select` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/textarea-current-final-r1/checks.json` (8 tests, exit 0); source `crates/liora-components/src/select.rs` | 为 `select` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-101` | `selectable_text` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/selectable_text.rs` | 为 `selectable_text` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-102` | `selectable_text_group` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/selectable_text_group.rs` | 为 `selectable_text_group` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-103` | `settings` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/settings.rs` | 为 `settings` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-104` | `shell` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/shell.rs` | 为 `shell` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-105` | `sidebar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/sidebar.rs` | 为 `sidebar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-106` | `signal_meter` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `1bc652003da7` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch41-SignalMeterWifi/main-publication.json`; source `crates/liora-components/src/signal_meter.rs` | 为 `signal_meter` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-107` | `skeleton` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/taskc-realhost-q1blda71/summary.json`; native acceptance not claimed; focused receipt `/home/neo/liora-claude-reaudit-20261208/taskc-realhost-q1blda71/summary.json`; source `crates/liora-components/src/skeleton.rs` | 为 `skeleton` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-108` | `slider` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | directory: `/home/neo/liora-claude-reaudit-20261208/slider-keyboard-r1`; native: `/home/neo/liora-claude-reaudit-20261208/controls-current-final-r2/r5-final-main-native-verification.json`; focused receipt `/home/neo/liora-claude-reaudit-20261208/selection-controls-20261209T012438/receipt.json` (6 tests, exit 0); source `crates/liora-components/src/slider.rs` | 按 P1-04/P1-12：在 bounded native pass 外验证 keyboard role/value、Tab stop、disabled、跨 slider drag、focus 与 reduced-motion |
| `COMP-109` | `space` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/space.rs` | 为 `space` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-110` | `sparkline` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `5b5cb980156e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch27-C05V3/main-publication.json`; source `crates/liora-components/src/sparkline.rs` | 为 `sparkline` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-111` | `spinner` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/candidate-bar-final-batch-bpdok4ni/summary.json` (3 tests, exit 0); source `crates/liora-components/src/spinner.rs` | 为 `spinner` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-112` | `splitter` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/splitter.rs` | 为 `splitter` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-113` | `statistic` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | 附录 M 同轮 Linux 双应用 Statistic 五变体共 10 PASS，历史结果见附录 C–F、M | 仍需验证矩阵外的行为、读屏与跨平台边界 |
| `COMP-114` | `status_bar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/status_bar.rs` | 为 `status_bar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-115` | `steps` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/status-controls-1a1QgcnO/publication-receipt.json`; 1 named test(s): `status_controls::steps_paint_the_active_and_failed_nodes_and_progress_connectors`; Horizontal and vertical native GPUI painted node states, error override, connector geometry, descriptions, constrained height and active redraw transitions; native acceptance not claimed; source `crates/liora-components/src/steps.rs` | 在已发布垂直 connector 修复与 2 个 focused GPUI 回归外，补清单要求的剩余跨平台、读屏、IME 和公开行为边界；不得把 CI 视为 native acceptance |
| `COMP-116` | `switch` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/controls-motion-20261209T011924/receipt.json` (2 tests, exit 0); historical commit `35b850f37b9e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch21-ThemeV2/main-publication.json`; source `crates/liora-components/src/switch.rs` | 为 `switch` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-117` | `table` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 11 named test(s): `table::interaction_tests::loading_overlay_blocks_sorting`, `table::interaction_tests::sorting_survives_redraw_without_explicit_id` …; Pointer sort ownership and cycles, cross-table release, sibling buttons, wheel, hover fills, loading and reduced motion; native acceptance not claimed; source `crates/liora-components/src/table.rs` | 为 `table` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-118` | `tabs` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 6 named test(s): `tabs::tests::closing_tab_keeps_a_remaining_pane_active`, `tabs::tests::clicking_header_padding_selects_the_tab` …; Navigation, activation, closing, pending delete and pointer padding; native acceptance not claimed; source `crates/liora-components/src/tabs.rs` | 为 `tabs` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-119` | `tag` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `35b850f37b9e` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch21-ThemeV2/main-publication.json`; source `crates/liora-components/src/tag.rs` | 为 `tag` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-120` | `terminal` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/terminal.rs` | 为 `terminal` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-121` | `text` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/text.rs` | 为 `text` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-122` | `textarea` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | directory: `/home/neo/liora-claude-reaudit-20261208/textarea-navigation-20261209T012914`; native: textarea-ci-20261209T031128-2862652 SCOPED_PASS; publication: 28d0f7b7fc7542f0b2f65a4fd1afd0d1fe97df5b; tests: `60 mixed methods, including36 Input/Textarea/OTP;16 navigation data cases in one method`; source `crates/liora-components/src/textarea.rs`；P1-01a rejected deletion scoped 修复完成，12 组 dispatch/双 RED mutant/恢复 GREEN，证据见 Appendix G | 按 P1-01/P1-15：补实际 caller 的焦点、逻辑行/换行 caret、Enter/Backspace、IME、composition 与平台证据 |
| `COMP-123` | `time_picker` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; historical commit `84b694b7165a` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch9-TimePicker/main-publication.json`; source `crates/liora-components/src/time_picker.rs` | 为 `time_picker` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-124` | `timeline` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/timeline.rs` | 为 `timeline` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-125` | `timer` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `🔄 正在做` | `—` | native record `{'run_id': 'theme-ci-20261208T205011-3785127', 'status': 'DIAGNOSTIC_ONLY_SCOPE_GAP', 'receipt': '/home/neo/liora-claude-reaudit-20261208/scope-gap-theme-ci-20261208T205011-3785127/native-scope-receipt.json', 'case_receipts': ['/home/neo/liora-navigation-theme-c1.0SGPZu/native-run-theme-ci-20261208T205011-3785127/evidence/docs-timer-Deploy-window-result.json', '/home/neo/liora-navigation-theme-c1.0SGPZu/native-run-theme-ci-20261208T205011-3785127/evidence/gallery-timer-Deploy-window-result.json'], 'b | P1-03a 初始完成态 disabled Tab/Reset+Enter 重启与 focus/callback 次数回归完成，见 Appendix I；在 scoped native pass 外仍需完整 Start/Pause/Resume/Reset、真实倒计时、native/平台生命周期证据 |
| `COMP-126` | `title` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/title.rs` | 为 `title` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-127` | `titlebar` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/titlebar.rs` | 为 `titlebar` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-128` | `todo` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/todo.rs` | 为 `todo` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-129` | `tooltip` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 19 named test(s): `tooltip::interaction_tests::closing_the_owner_retires_help_without_another_render`, `tooltip::interaction_tests::escape_in_another_window_does_not_dismiss_the_visible_help_owner` …; Hover bridge and exit, focus, Escape precedence and owner cleanup; native acceptance not claimed; source `crates/liora-components/src/tooltip.rs` | 为 `tooltip` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-130` | `tour` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/tour.rs` | 为 `tour` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-131` | `transcript` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/transcript.rs` | 为 `transcript` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-132` | `transfer` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `✅ 已完成` | `2026-12-13 00:11:49 +08:00` | `crates/liora-components/tests/transfer_dispatch.rs` 使用实测 item/move-button bounds，验证 disabled row inertness、选中绘制、准确 on_change keys 与双向移动；selector RED→GREEN；focused 1 passed；rustfmt/diff/CTX checks 通过；独立 review `APPROVE`；commit `c42b15e7`；仅 GPUI TestWindow，不是物理 native 验收 | 首个可重复 public 行为 seam 已建立；剩余 Transfer 状态覆盖、Gallery/Docs 入口、native 与平台边界仍由 P1-06/P1-08—P1-16 单独验收 |
| `COMP-133` | `tree` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `ebbd8fa9eee1` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch26-TreeCheckboxV2/main-publication.json`; source `crates/liora-components/src/tree.rs` | 为 `tree` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-134` | `tree_select` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 6 named test(s): `tree_select::tests::tree_select_filter_keeps_matching_parents`, `tree_select::tests::tree_select_label_map_flattens_tree` …; Pointer and keyboard selection, filtering, disabled rows, overflow and retained input; native acceptance not claimed; source `crates/liora-components/src/tree_select.rs` | 为 `tree_select` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-135` | `upload` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; historical commit `2faa160b4866` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch10-Upload/main-publication.json`; source `crates/liora-components/src/upload.rs` | 为 `upload` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-136` | `virtualized_list` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/virtualized_list.rs` | 为 `virtualized_list` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-137` | `virtualized_table` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | scoped receipt `/home/neo/liora-claude-reaudit-20261208/interaction-batch-OSLgnPAr/release-check-jTx6nkE3/receipt-2p_6oqtm/publication.json`; 14 named test(s): `virtualized_table::interaction_tests::loading_overlay_blocks_row_selection_and_unloading_restores_it`, `virtualized_table::interaction_tests::loading_between_sort_press_and_release_cancels_the_gesture` …; Sort, row presses, loading, sibling identity, wheel, mounted state, viewport subset, hover, footer and reduced motion; native acceptance not claimed; sour | 为 `virtualized_table` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |
| `COMP-138` | `virtualized_tree` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | historical commit `a95d1b5f26ed` receipt `/home/neo/liora-main-delivery-20261203.DKaCZ2/batch22-RuntimeFourFix/main-publication.json`; source `crates/liora-components/src/virtualized_tree.rs` | 为 `virtualized_tree` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-139` | `watermark` | 建立首个可重复的真实 public 行为复验；不能只靠 compile-only、源码字符串或旧报告 | `⬜ 未做` | `—` | matrix status `NOT_REVERIFIED`; Not independently enumerated yet; source `crates/liora-components/src/watermark.rs` | 为 `watermark` 建立 public 构造/实际 caller 的行为 seam；覆盖适用的主要状态、pointer/keyboard 和回调结果；核对 Gallery/Docs 构造入口，并按 P1-07/P1-08 记录 focused 命令与失败证据 |
| `COMP-140` | `window_frame` | 补齐已有 scoped 测试之外的剩余行为、原生/平台边界；不得将局部 pass 视为全项完成 | `⬜ 未做` | `—` | focused receipt `/home/neo/liora-claude-reaudit-20261208/final/checks.json`; source `crates/liora-components/src/window_frame.rs` | 为 `window_frame` 在已有 scoped evidence 之外逐项闭合公开行为边界；按 P1-06/P1-08—P1-16 记录实际调用路径、focused/native 证据及尚未支持的平台边界 明确区分未验边界：Windows, macOS, physical IME, spoken screen reader, multi-monitor |

## Appendix B — 暂停与受保护工作项逐项状态

| ID | 工作项 | 状态 | 完成时间 | 边界与恢复条件 |
|---|---|---|---|---|
| HOLD-01a | `markdown` 新开发 | `⏸️ 暂停` | `—` | 除非用户明确解除暂停，否则本期不开发；不计为完成见上表 `COMP-` 控件剩余验收 |
| HOLD-01b | `MarkdownView` 新开发 | `⏸️ 暂停` | `—` | 除非用户明确解除暂停，否则本期不开发；不计为完成 |
| HOLD-01c | `MarkdownEditor` 新开发 | `⏸️ 暂停` | `—` | 除非用户明确解除暂停，否则本期不开发；不计为完成 |
| HOLD-01d | `pdf_reader` 新开发 | `⏸️ 暂停` | `—` | 除非用户明确解除暂停，否则本期不开发；不计为完成见上表 `COMP-` 控件剩余验收 |
| HOLD-02 | WebView polish | `⏸️ 低优先级` | `—` | 只保留独立 opt-in crate，不进入默认 SDK、Gallery 或 Docs |
| HOLD-03 | 签名、公证、系统安装、信任库、release/tag | `⏸️ 受保护` | `—` | 只做仓库内可验证的 dry-run 和安全检查 |

CommandPalette 与 Transfer 的 deferred proposals 已分别由 P0-01/P0-02 完成 scoped 回归与 review；剩余 native、平台和完整状态边界仍按各自控件行及 P1 工作项验收

## Appendix C — retry2 双应用 30 场景账目与证明缺口

- 记录时间：`2026-12-13 13:38 +08:00`；本节不是完成时间，P0-04/P0-05 均未验收
- Run ID：`displays-20261213T131100-496916`
- Packet：`/tmp/liora-p0-04-native-full30-retry2-20261213/`；证据目录：`/tmp/ld-displays-20261213T131100-496916/evidence/`
- 固定枚举：packet 的 `batch_contract.py:3-5`，两应用 × 三页面 × 五个宽度/主题变体，共 30 个场景；页面内示例块不另计场景
- 总结果：`/tmp/ld-displays-20261213T131100-496916/result.json` 的 `exit_code=1`；packet 的 summary 为 `FAILED`，源码、ELF、observer unchanged 均为 true
- Source manifest SHA-256：`623fc7ab243c7a58a16401e4a924088ce38884847b09b3df8e43832cbff0a270`
- Gallery ELF SHA-256：`58ec8e7419b6d2d2516ddabe29878d47d8f92c4fe2db6ed9117775c1a9874d6c`
- Docs ELF SHA-256：`bdf5fbb12c6041729d75f78527043e6f8ca7d6c030f34038661e173958e61b9e`
- Closure：`/tmp/ld-displays-20261213T131100-496916.closure.json`；`live_identities=[]`、`remaining_sockets=[]`，但 `runner_exit=1`、`strict_closure_exit=1`、status FAILED；资源退场不能写成总 gate 通过

| 页面 / 宽度 / 主题 | Gallery | Docs | 证据或未执行原因 |
|---|---|---|---|
| Statistic / 1568 / light | PASS | PASS | 两应用 `*-displays-Statistic-1568-light-complete.json` |
| Statistic / 1568 / dark | PASS | PASS | 两应用 `*-displays-Statistic-1568-dark-complete.json` |
| Statistic / 1568 / light-return | PASS | PASS | 两应用 `*-displays-Statistic-1568-light-return-complete.json` |
| Statistic / 1024 / light | PASS | PASS | 两应用 `*-displays-Statistic-1024-light-complete.json` |
| Statistic / 1024 / dark | PASS | PASS | 两应用 `*-displays-Statistic-1024-dark-complete.json` |
| Kbd / 1568 / light | FAILED | FAILED | 两应用 `*-displays-failure.json`：KbdComposition 绿色 `⌘S` 的 `insufficient subpixel channel endpoints`；Basic/Sizes 子块通过，不等于本场景通过 |
| Kbd / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED | 前一 Kbd 变体 observer 失败，未执行 |
| Kbd / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED | 前一 Kbd 变体 observer 失败，未执行 |
| Kbd / 1024 / light | NOT_EXECUTED | NOT_EXECUTED | 前一 Kbd 变体 observer 失败，未执行 |
| Kbd / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED | 前一 Kbd 变体 observer 失败，未执行 |
| Layout / 1568 / light | NOT_EXECUTED | NOT_EXECUTED | Kbd 页 observer 失败，未进入 Layout |
| Layout / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED | Kbd 页 observer 失败，未进入 Layout |
| Layout / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED | Kbd 页 observer 失败，未进入 Layout |
| Layout / 1024 / light | NOT_EXECUTED | NOT_EXECUTED | Kbd 页 observer 失败，未进入 Layout |
| Layout / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED | Kbd 页 observer 失败，未进入 Layout |

合计：10 PASS、2 FAILED、18 NOT_EXECUTED，共 30；失败是 observer 证明义务未满足，不据此认定 Kbd 产品缺陷，也不独立验收 Statistic/Kbd/Layout

### 前景合同的未闭合点

- 冻结捕获回放 `/tmp/liora-p0-04-kbd-native-replay-20261213/test_scene_assertions.py`：unittest 报告 `Ran 7 tests`、3 个 failure 记录；其中 Composition 方法的两应用 subTest 各失败，另一个失败为三像素伪造 glyph 未被拒绝；不能把 subTest failure 数直接当成失败方法数，也不能删除负例或据此放宽判据
- 源码指定绿色 `⌘S` 前景 `(22,101,52)`、背景 `(220,252,231)`，实际通道最小值 `(28,101,56)`；这不是 exact tint 已被证明，也不是错误颜色的充分证据
- `third_party/gpui/crates/gpui_wgpu/src/shaders_subpixel.wgsl:39-55` 和 `wgpu_renderer.rs:897-907` 使用逐通道 coverage 与双源混合，不保证每个字形出现全覆盖端点
- 独立 review `Bound Kbd glyph proof`：逐通道 RGB 区间与非空 footprint 只能提供颜色兼容性，无法独立证明精确 tint 或字形身份；禁止把该诊断降格后的合同用于 native acceptance
- 外部 probe `/tmp/liora-p0-04-glyph-probe-20261213/`：首次 pinned offline 编译通过，但直接查询 `monospace` 失败、未导出 glyph；修正为源码有序 fallback 后，`Ctrl`/`⌘S` 六个 glyph 共 360 raster 字节，3 次输出一致；guard/resolver 5 tests PASS；只证明 12px/scale1/phase0/grayscale public API 可行性
- Probe 独立静态审查未发现重要问题、fresh Cargo check PASS；Rust 1.100.1 缺少 Clippy，完整 reviewer validation 被环境阻塞，不记全绿
- 应用字体路径源码追踪：Kbd 请求继承的 `monospace` 500/Normal，但 GPUI fallback descriptors 自身为 400/Normal；Linux constructor 的 IBM Plex Sans 不是自动注册，也不是唯一实际字体；`font-kit`、MiSans 外部注册和 per-glyph shaping fallback 必须分别处理
- `2026-12-13 14:12 +08:00` 离线候选 `/tmp/liora-p0-04-whole-mask-20261213/`：public pinned exporter 开启 font-kit，为每应用 6 label × 3 size 导出 504 个 phase/mode raster；每应用 system inventory 497 faces、10 registered font files、494 个去重文件 SHA-256；两次 raw label/raster 结果一致且字体文件 hash 未变，但独立 inventory instance 不等于运行进程 glyph-to-file 身份证明
- 候选完整标签匹配枚举 coherent global X-origin、源码四相位、整体平移和灰度/RGB 模式，比较 AT text crop + 1px halo 全部 RGB；使用源码默认 gamma/contrast 作为诊断假设，20 个历史 keycap crop 均匹配、最大通道误差 1，不回写旧 native FAILED receipt，不据此关闭联合 gate
- 候选验证：whole-mask 5 unit methods PASS；actual-capture mutants 4 methods 含 subTest PASS，覆盖 blank、三像素伪造、缺笔、填孔、额外 halo、越域 RGB、同 rounded width 错标签、单 glyph 相位扰动、错误前景/背景、width 与 gamma1.0 mutation；中间 coverage 的独立高精度 Decimal source oracle RGB `(135,202,103)` 通过；JSON contract 每应用 5 tests PASS，alpha-only coverage negative 经 RED→GREEN；exporter failed-output destination exit 1；exclusive diagnostic output 重跑失败关闭、旧 hash 不变
- 初步 exporter review 的 alpha-only coverage 与 stdout final flush 问题均已修正；security review 未发现 CRITICAL/HIGH，唯一 conditional output-link 覆盖问题改为 exclusive create；完整 matcher 独立 review 未发现新的具体缺陷，仅批准受限离线诊断；共同 renderer policy、数值误差预算和 fresh-run font/environment binding 仍须闭合
- 冻结 helper 实际会重设 HOME/XDG 目录，不能将当前 shell 字体 inventory 直接当作 native inventory；下一版 reference 需在同等空私有目录和固定 FONTCONFIG/rendering 环境下独立生成并绑定，旧 20 crop match 保留为诊断
- 下一步先闭合候选 review 与 font/environment/reference binding，再准备 fresh paired full30 one-shot；不得只删除 endpoint 或凭历史截图选字体/调宽误差预算；整数 AT extents 不含单 glyph quantized origin，不宣称唯一实际 tint/font/phase
- 此前初次新 packet 的 XTest release 失败与 retry 的精确前景像素不足均保留原 packet，不覆盖、不重新消费 one-shot gate
- 保留旧基线入口：Kbd scoped receipt `/home/neo/liora-claude-reaudit-20261208/static-transfer-r1/checks.json`；Statistic 旧 run `displays-20261210T005056-972623` 的 8-capture replay `/home/neo/liora-claude-reaudit-20261208/r7-native-execution-r1/main-reached-scenes-replay.json`，旧状态 `PARTIAL_OBSERVATIONS_JOINT_FAILED`；新账目不抹除这些历史边界

## Appendix D：whole-label raster packet 的前置绑定失败

- 记录时间：`2026-12-13 14:49 +08:00`；不是完成时间，P0-04/P0-05 与耦合组件仍未验收
- Packet：`/tmp/liora-p0-04-native-full30-raster-20261213/`；run：`displays-20261213T144650-1059286`；证据：`/tmp/ld-displays-20261213T144650-1059286/`
- 独立 reference 使用同 native 空私有 HOME/XDG 与固定 Fontconfig、gamma/contrast、`LC_ALL=C.UTF-8`；424 system faces、421 个去重字体文件/应用，raw label/raster 与此前 shell export 一致
- 观察器替换 keycap endpoint 断言为完整 coherent whole-label RGB + 1px halo 比较，整批固定 subpixel mode、最大误差 2；这是有界 source compatibility，不证明唯一实际 font/tint/phase，也不是任意 GPU 精度定理；没有根据失败放宽预算
- 独立 review 发现并闭合暗色透明度顺序缺陷：保留 authored white RGB 与 opacity 0.82，gamma 后乘 opacity；独立 Decimal dark crop RED→GREEN、误差 0，旧 precomposited 模型被拒绝；另闭合 `PYTHONOPTIMIZE`/`-O` 禁用 assertions 的 fail-open，四个入口以普通 if/raise 拒绝
- 联合 48 offline test methods PASS；最终 review 验证 54/54 bound files、16 observer members、25,197 个完整源码文件、双 ELF 与 helper/reference/exporter bytes；此审批仅允许一次新 native 尝试，不是验收
- Source manifest SHA-256：`fa8eb0bd258186b831ba98c0aa02bf8d125aff4c8742204ac4b5794da16d1ed5`；Gallery ELF：`7b8f19b7e4c70ceaa7950b4060e3d96317732164ba339fff66e5ae811b4b458a`；Docs ELF：`b1cfa30a3829ecab75c4c6ab3075d0dee9939c64e7468ecbcb7a8b898af70d84`
- 实际两应用均在首个场景前失败：`AssertionError('invalid app starttime ticks')`；native driver binding 的 `proc_starttime_ticks` 是 canonical decimal string，font contract 的 int-only schema 与真实调用方不一致；这是 observer 集成缺陷，不是 Kbd/Statistic/Layout 产品缺陷
- 新 run summary：`source_unchanged=true`、`elf_unchanged=true`、`observers_unchanged=true`、`font_inputs_unchanged=true`；strict closure `live_identities=[]`、`remaining_sockets=[]`，但 `runner_exit=1`、`strict_closure_exit=1`，总结果 FAILED
- 独立分项收据：`/tmp/ld-displays-20261213T144650-1059286/scene-accounting.json`；两应用各 15 scene slot 全部 NOT_EXECUTED，另列 2 个应用级 preflight FAILED；没有场景实际运行，不能计为 2 个 FAILED 场景

| 页面 / 宽度 / 主题 | Gallery | Docs |
|---|---|---|
| Statistic / 1568 / light | NOT_EXECUTED | NOT_EXECUTED |
| Statistic / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Statistic / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Statistic / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Statistic / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1568 / light | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / light | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |

- 后续只在新 source-only 候选 `/tmp/liora-p0-04-native-full30-raster2-20261213/` 修正 schema：按真实 driver seam 测试 canonical decimal string，内部数值比较时转换、输出保留 binding 原类型，并保留非法类型、PID 重用、退场、环境隐私负例；原 packet/失败证据/已消费 one-shot 不改不重跑
- 新建 release/probe target 共约 4 GiB 已在保存 ELF/provenance 后清理；预先存在且归属未核实的 delivery target 未删除；本轮没有产品源改动、未提交推送

## Appendix E：raster2 暗色圆角观察器失败

- 记录时间：`2026-12-13 15:16 +08:00`；不是完成时间，耦合组件与 P0-04/P0-05 均未验收
- Packet：`/tmp/liora-p0-04-native-full30-raster2-20261213/`；run：`displays-20261213T145543-1125741`；证据：`/tmp/ld-displays-20261213T145543-1125741/`
- 修正真实 driver canonical decimal string starttime seam，内部数值比较、输出保留原类型；33 font methods 与真实 owned 非 UI 子进程双应用环境绑定通过，独立 code/security delta review 无阻塞
- 运行前 52 offline methods PASS，54 bound files/16 observer members 与 source/ELF 独立复核通过；这些只授权一次尝试，不代表验收
- Source manifest SHA-256：`71acf39bf000f6b2f521746696496504b0aa0de53865e0015940c9a4c8c4f495`；Gallery ELF：`f370b25d3a43dd3f4b12211f09e382f79c9b6a9185436f406040e9e0546d1e9d`；Docs ELF：`ed623f2e0042b9cc3f0ff1cfbce3b7d8b593edcfcd6236ae1126220897b33d50`
- 分项收据：`/tmp/ld-displays-20261213T145543-1125741/scene-accounting.json`，本轮独立合计 12 PASS、2 FAILED、16 NOT_EXECUTED
- Gallery 失败捕获为 `gallery-displays-Kbd-1568-dark-KbdBasic`，Docs 为 `docs-displays-Kbd-1568-dark-KbdComposition`；两者圆角像素实际 `(58,58,62)`、旧 observer 预测 `(62,62,65)`，不可假定两应用都在 Basic 子块失败
- Summary 的 source/ELF/observer/font inputs unchanged 均 true；closure `live_identities=[]`、`remaining_sockets=[]`，但 runner/strict closure exit 均 1，总 gate FAILED

| 页面 / 宽度 / 主题 | Gallery | Docs |
|---|---|---|
| Statistic / 1568 / light | PASS | PASS |
| Statistic / 1568 / dark | PASS | PASS |
| Statistic / 1568 / light-return | PASS | PASS |
| Statistic / 1024 / light | PASS | PASS |
| Statistic / 1024 / dark | PASS | PASS |
| Kbd / 1568 / light | PASS | PASS |
| Kbd / 1568 / dark | FAILED | FAILED |
| Kbd / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Kbd / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / light | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |

- 源码 `third_party/gpui/crates/gpui/src/style.rs:713-755` 先画背景，再独立画透明背景的边框 quad；旧 observer 使用预混合边框端点，再乘 coverage，不能正确表达暗色原始 white/0.24 border 与 white/0.09 fill
- 新 source-only `/tmp/liora-p0-04-native-full30-raster3-20261213/` 保留原始 RGBA 并按两次绘制预测；实际暗色失败块与独立 Decimal oracle 经 RED→GREEN，数学预测 `(58,58,61)` 与真实蓝通道相差 1，仍使用固定边框容差 1，字形预算 2 不变；缺角、错误 alpha 与既有字形负例拒绝，46 本地 methods 加 9 原有 matcher/mutant methods 共 55 PASS
- Raster3 独立 delta review 无具体阻塞，复核 8 focused methods 与实际 Docs 绿色 opaque fill/white border alpha 0.24 路由；仅批准 source/test delta，尚无新 build/freeze/READY/native attempt；所有离线回放都不回写已冻结失败轮次，不跨轮拼接成完整通过
- 本次新 release target `2,877,363,614` 字节已在保留双 ELF/receipt 后清理；预先存在且归属未核实的 target 与主工作区 WIP 不动；无产品改动，未提交推送

## Appendix F：raster3 同轮 20 PASS 与 Layout 导航观察器失败

- 记录时间：`2026-12-13 15:31 +08:00`；不是完成时间，P0-04/P0-05 与耦合组件仍未验收
- Packet：`/tmp/liora-p0-04-native-full30-raster3-20261213/`；run：`displays-20261213T152304-1268491`；证据：`/tmp/ld-displays-20261213T152304-1268491/`
- 两次 quad alpha 修正经过 55 offline methods 与独立 delta review；fresh release build 成功、25,197 source files 未变；最终独立 review 验证 79/79 bound files、16 observer members、双 ELF/helper/font；READY 仅授权一次新运行，native_acceptance 仍 false
- Candidate freeze SHA-256：`2a01b0daf2c8bc60db360e4a7c4a6b5268dbb029bbe623b6952ee8fd6a85f34e`；observer binding：`205dfc61d76f482ee70e5f0b3d875e926a604683d8e44e1d536bec8a5c4935a5`；READY：`59d329112e8b858f671f2732fd5cfbe4947ce24b6cf7a7447799959a76e923e9`
- Source manifest：`a32880a7c2f22d4cdba17a8a08d2b0711104a8350b2bdeaa0b7e7f9d9881588a`；Gallery ELF：`d44bbb4241b96a3d6aa566fa87be9d659be2b8395eff3b3708878f67a565f518`；Docs ELF：`350ffb54c80d690bf760fb9cc3f069e578ccd7b1164fba536789c7071c73606c`
- 独立分项收据：`/tmp/ld-displays-20261213T152304-1268491/scene-accounting.json`，SHA-256 `05790c6ec4aa5682c9f06ce635ddc8df303f49d568054677d91e1677024df1d1`

| 页面 / 宽度 / 主题 | Gallery | Docs |
|---|---|---|
| Statistic / 1568 / light | PASS | PASS |
| Statistic / 1568 / dark | PASS | PASS |
| Statistic / 1568 / light-return | PASS | PASS |
| Statistic / 1024 / light | PASS | PASS |
| Statistic / 1024 / dark | PASS | PASS |
| Kbd / 1568 / light | PASS | PASS |
| Kbd / 1568 / dark | PASS | PASS |
| Kbd / 1568 / light-return | PASS | PASS |
| Kbd / 1024 / light | PASS | PASS |
| Kbd / 1024 / dark | PASS | PASS |
| Layout / 1568 / light | FAILED | FAILED |
| Layout / 1568 / dark | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1568 / light-return | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / light | NOT_EXECUTED | NOT_EXECUTED |
| Layout / 1024 / dark | NOT_EXECUTED | NOT_EXECUTED |

- 本轮合计 20 PASS、2 FAILED、8 NOT_EXECUTED，不与历史轮次拼接；两应用首个 Layout theme-settled/input 均报 `AssertionError('sidebar source spacing mismatch')`，尚未完成 Layout 内容验收，不能据此断言 Layout 产品缺陷
- Summary source/ELF/observer/font inputs unchanged 均 true；closure 无 live identity/socket 残留，但 runner/strict closure exit 均 1，整体 gate FAILED
- 新自建 release target `2,877,382,668` 字节在保留 ELF/receipt 后清理；旧失败包、当前失败 run、截图、reference 和所有必要 provenance 保留；主工作区 WIP 未动
- 用户明确要求“继续 下一批”，当前转入 P1-01 Input/Textarea 的独立行为复验；本批维持正在做/未验收，不独立关闭 Kbd/Statistic，不重跑已消费 raster3，不开始新 Layout observer 尝试；后续以独立新候选处理该 blocker

## Appendix G：Input/Textarea rejected deletion 的 bounded 修复

- Scoped 完成时间：`2026-12-13 15:55:06 +08:00`；仅 P1-01a，P1-01、COMP-059/COMP-122 完整验收仍未完成
- 证据目录：`/tmp/liora-input-rejection-20261213/`；生产变更仅共享 Input Backspace/Delete 先计算候选范围，再复用 `apply_value_with_selection` 校验后提交；公开 API、初始超限值与 Unicode scalar 计数合同不变
- 首次 RED：Textarea 真实 GPUI keystroke/input dispatch 在 `abcd`、End、Backspace 被 max_length 拒绝后，Shift-Home + X 得到 `Xd` 而非 `X`；`red.log`/`red-exit.json` exit 101；修复后四组 ASCII/Unicode Backspace/Delete GREEN
- 补充 Input filter dispatch 八组覆盖相同锚点、已选中删除、首尾 no-op；拒绝/无操作零 callback，后续有效替换一次 callback；最初 fixture callback 参数数量编译失败保留于 `filter-green.log`，修正为现有二参数合同后 `filter-green-corrected.log` 为 1 PASS，不将编译失败当作 bug RED
- 最终正常 profile：`final-coverage.log` 组件 1089 PASS/0 FAILED/1 ignored；`final-workspace.log` 工作区 1627 PASS/0 FAILED/5 ignored；`final-all-target.log` check exit 0；对应 `*-exit.json` 保存命令与环境，debug_assertions 未关闭，未加 suppression
- LLVM 23.1 工具配合 pinned rustc 1.100.1：`final-coverage.json` 与 `coverage-summary.json`；文件行覆盖包含测试代码，Input `1745/2059 = 84.7499%`，Textarea `383/391 = 97.9540%`；五个编辑方法 code regions `61/62` 命中，不等价于 branch coverage；未测 branch/全 SDK 覆盖率
- Mutation：只恢复 HEAD 的 Backspace/Delete，保留新 helper/两条测试，两条均失败（`Xd` vs `X`，0 PASS/2 FAILED）；精确恢复 reviewed Input SHA-256 `2fae41ae70509cc4eb0199be444fe51d09664d0c68b79356e73d56c212d3f067` 后 2 PASS；见 `mutant-red.log`、`restored-green.log`、`mutation-receipt.json`，未改主工作区
- 独立 general/Rust 源码与补充测试 review `APPROVE`，security review 无新增问题；`code-review.txt`、`security-review.txt`；专用 Rust reviewer 因 pinned toolchain 缺 cargo-clippy 停在 gate，未执行源码 review，不计为审批，不安装或绕过；既有 warning 未压制
- 较早 release-profile 扩大套件 `components-lib.log` 为 866 PASS/221 FAILED/1 ignored，失败涉及 GPUI 在 release 关闭 debug selector/bounds 记录；保留该失败，不宣称该轮通过，也不把全部失败无证据归为产品回归
- 仍需单列验证：既有 accepted internal edit 的 marked_range 更新风险、物理 native IME/composition、跨平台与读屏；当前 evidence 是 GPUI TestWindow，不能扩大 native/IME 验收；P0-04/P0-05 的 Layout observer blocker 与 frozen packet 保持不变
- 已以 `3fa4eef780f66e107f542b0814c7c1c0c3a4a203` 正常快进推送至授权 origin/main，并以远端 SHA 复核；随后转入 NavigationMenu，下一控件 Timer
- 本次两个自建 target 均在检查所有权/目录与保留 merged profdata 后删除，logical 文件字节合计 `15,509,643,560`（不是实际释放空间计量）；`cache-cleanup.json` 记录文件数/字节/删除结果；保留日志/覆盖率/收据，不清理主工作区或未确认所有权的旧 target

## Appendix H：NavigationMenu held-key focus ownership 测试加固

- Scoped 完成时间：`2026-12-13 16:08:33 +08:00`；仅 P1-02a，P1-02/COMP-075 完整 native/主题/平台验收仍未完成
- 源码仅改 `navigation_menu_keyboard_tests.rs`；三种 mode 复用真实 AppWindowFrame、菜单和 FocusHandle，不改产品逻辑/API，不给已有正常行为编造 bug/fix
- Baseline `baseline.log` 六条 PASS；新增 `space_release_after_tab_does_not_activate_a_different_same_label_row` 首次即 GREEN，纵向、横向、折叠三组均验证不同 ID/同标签行的焦点归属
- 事件链：A 的 Space down + held-repeat 不触发回调；Tab 进入 B 后旧 Space up 仍零回调；B 新的完整 Space 只选 `b` 一次，Shift-Tab 回 A 后 Enter 使结果恰为 `[b, a]`；正向激活与实际 FocusHandle 对照避免只测“没有事件”
- 原 `press` 的 keyup/draw 顺序不变；抽取 fallible `release`，`focused`/bounds 缺失通过 Result 传播，三个原测试入口同步处理；触及文件无 unwrap/expect/panic/allow/expect suppression，未弱化原断言
- 证据目录 `/tmp/liora-navigation-reverify-20261213-5d713yts/`：`scoped.log` 为 7 PASS/0 FAILED/0 ignored；`workspace.log` 为 1628 PASS/0 FAILED/5 ignored；`all-target.log` check exit 0；对应 exit JSON 记录 pinned toolchain、offline/locked 与专属 target
- `verification.json` 绑定测试源码 SHA-256 `1b49599b7e0e5f0e7dccf9887fc2215e93a2f192d3a6595fedc4a700e4d74212` 及日志 SHA；独立 `code-review.txt` APPROVE，无新增 findings；rustfmt、CTX validate、diff check 通过
- 本批是 test-only 覆盖增量，没有新生产代码覆盖率、branch coverage、物理 native、打开 popup 的主题变化或跨平台声明；pinned Clippy 缺失与原有 warnings 不隐瞒，不安装/降级/压制；原 wrapper 固定偏移 pointer case 的 measured-row 加固仍未做
- 已以 `0a20d6498f9f182c905fdddbf18d34a9a6b4e1aa` 正常快进推送至授权 origin/main，远端 SHA 已确认；随后进入 Timer；完整 NavigationMenu 行保持正在做，native full30 的 Layout observer 失败不受影响
- 本批自建 target 已检查后移除：12,952 files、`12,284,031,334` logical bytes（不是实际释放空间计量）；`/tmp/liora-navigation-reverify-20261213-5d713yts/cache-cleanup.json` 保留所有权/删除收据；测试日志、主工作区、旧 frozen packet 与未知所有权 cache 均未删除

## Appendix I：共享 Timer 完成态 Reset 键盘回归

- Scoped 完成时间：`2026-12-13 16:19 +08:00`；仅 P1-03a，完整 Timer 与真实等待完成/native/平台验收未关闭
- 只改 `apps/liora-docs/content/snippets/timer/controls.rs` 的 cfg(test) 区域，生产 prefix 与 HEAD byte-identical；Gallery `timer_demo`、Docs count_up/count_down 与 check_snippets 复用该文件
- SDK baseline 13 PASS、共享 Gallery caller baseline 2 PASS；新增 `completed_countdown_skips_disabled_toggle_and_reset_reenables_keyboard_start` 首次即 GREEN，未发现产品 bug，不改业务/API/SDK/依赖
- 从已完成快照（duration 30s、elapsed 40s）开始：逆向 Tab 只保留 Reset stop，禁用 toggle 未插入；Reset Enter 保持焦点、paused/0 elapsed/30s remaining/unfinished；Shift-Tab 到重新启用的 Start，Enter 开始、Space 暂停，toggle focus 不变
- factory 调用次数恰为 1→2→3→4，与状态断言共同防止 no-op dispatch、错误目标、重复激活或 render 重建误通过；这是 seeded completion，不冒充真实时间等待到零
- 将相同 press helper 提至 tests module，保留 KeyUp/draw 顺序并传播 parse/focus/window-update Result；原 keyboard toggle 回归的状态、focus 和 factory 次数断言保留；触及文件无 unchecked exits/suppressions
- 证据目录 `/tmp/liora-timer-reverify-20261213-tu8fp4ea/`：`gallery-caller.log` 3 PASS，`docs-callers.log` 两个 binary 内四份共享副本合计 12 PASS，`workspace.log` 1633 PASS/0 FAILED/5 ignored，`all-target.log` check exit 0；对应 exit JSON 保留 pinned/locked/offline/专属 target
- `verification.json` 绑定 source SHA-256 `4d893d22e78a9ee35bc1308a8bc30f759a6b5c01037d8729d60af97af59549a8` 与所有日志；独立 `code-review.txt` APPROVE，无新增 findings；rustfmt、CTX、diff、production-prefix identity、unchecked-exit scan 通过
- 未新增生产覆盖率/branch 数字；未声称真实 timed completion、调度、pointer disabled、物理 native、读屏、主题或跨平台验收；缺失 pinned Clippy/既有 warning 不计通过、不绕过；旧 native/Layout/IME blocker 不变
- 已以 `332c239a6a0c3c308e3ffef421747468f33e50cb` 正常快进推送至授权 origin/main，远端 SHA 已确认；下一批 Collapse/Slider，完整 Timer 未关闭
- 本批自建 target 检查后移除：13,204 files、`13,091,970,105` logical bytes（不是实际释放空间计量）；`/tmp/liora-timer-reverify-20261213-tu8fp4ea/cache-cleanup.json` 保留所有权/删除收据；主工作区、旧 frozen packet 与未知所有权 cache 不动

## Appendix J：Collapse 正文焦点生命周期与 Slider 丢失 release 取消

- Scoped 子项 P1-04a 完成时间 `2026-12-13 16:36:34 +08:00`；完整 Collapse/Slider、motion/reduced-motion/native/平台验收不关闭
- 证据目录 `/tmp/liora-collapse-slider-reverify-20261213-_x3dbf2u/`，专属 build root `/home/neo/liora-collapse-slider-reverify-20261213.9sbhp27m/`；baseline 23 PASS/0 FAILED/0 ignored
- `new-boundaries-red.log`：Collapse 新 accordion 切换回归首次即 GREEN，不改生产逻辑；Slider 公开 pointer 派发真实 RED，左键 down 后收到无按钮 move，实际 callback `[3, 10]` 而非 `[3]`，exit 101（1 PASS/1 FAILED）
- Slider 唯一 move caller 是 `SliderElement::paint` 的 Capture listener；pinned GPUI `MouseMoveEvent::dragging()` 明确表示左键是否按下；修复仅在其为 false 时清除旧拖拽并返回，不改正常 release 提交/keyboard/numeric/public API
- 新 Slider 测试覆盖无按钮与右键 move 取消、后续 left-move/迟到 up 不复活、fresh left-down 可以正常拖拽和 release，最后 callback 精确 `[3, 10, 3, 10]`
- Collapse 新测试使用原有 Mounted fixture：打开第一正文并 Tab 穿过其 action，切换第二 panel 后第一 action 无 bounds、第二 header 保持焦点、Shift-Tab 跳过旧正文；第二正文真实 Enter callback 一次，边界 callback 零；未测移除当前正持焦点元素的自动恢复
- LLVM `coverage.log` 1092 PASS/0 FAILED/1 ignored；Slider file lines 423/438 = 96.5753%（含文件内测试代码），改动 `handle_mouse_move` 的 12/12 code regions 有执行；Collapse render 91/91 lines（既有代码），不冒充 branch 或全 SDK coverage
- `workspace.log` 合计 1635 PASS/0 FAILED/5 ignored；`all-target.log` check exit 0；`code-review.txt` 独立 general/Rust-source APPROVE、`security-review.txt` 无新增安全问题；这是 general reviewer 的源码审查，不冒充受 Clippy 环境阻塞的专用 Rust gate
- `mutation-receipt.json`：移除 guard 后 no-button move 错改值导致 RED；只保留 return 而不清除 ownership 后后续 left-move 复活导致 RED；两轮均 0 PASS/1 FAILED、exit 101；finally 精确恢复 reviewed Slider SHA `6e9bece25b7f7e89fbafa793382a152645ca218e87fd423dbe1d265605b34831`，随后 scoped 25 PASS
- `verification.json` 绑定源码/日志 SHA，`candidate-code.diff` 保留 reviewed delta，`coverage.profdata` 保留 merged profile；rustfmt、CTX validate、diff check、140 unique COMP rows 与触及 Rust 全文件 unchecked-exit/suppression 扫描通过
- 已以 `1704c1124882c60d65e375dda778e89704570e49` 正常快进推送至授权 origin/main，远端 SHA 已确认；下一批 ButtonGroup/Divider；缺失 pinned Clippy 与既有 warnings 不绕过，取消仍依赖收到 non-left move 或正常 release，不泛化为所有丢失 release 场景；不用 GPUI TestWindow 推断物理 native/跨平台验收
- 本批两个 owned target 与空 build parent 均检查后删除：17,606 files、`14,003,590,814` logical bytes（不是实际释放空间计量）；`cache-cleanup.json` 记录首轮对 LLVM 嵌套目录的 guard 中止（删除前）、实际目录检查及最终清理；merged profdata/日志/收据、旧 packet、主工作区与未知 cache 保留

## Appendix K：Divider 原生 GPUI 绘制矩阵

- Scoped P1-05a 完成时间 `2026-12-13 16:50:34 +08:00`；完整 ButtonGroup/Divider/native/平台验收与旧 Kbd/Statistic/Layout 联合 gate 不关闭
- 证据目录 `/tmp/liora-divider-reverify-20261213-wf09x0qh/`，本批 owned build root `/home/neo/liora-divider-reverify-20261213.3wa38xwf/`
- 复用前批最终 `workspace.log` 中实际 Gallery ButtonGroup dispatch 与 Divider label metadata 的 PASS；两者源码在该轮和 parent `1704c112` 相同，`build-context.json` 保留 named result 与日志路径，不重复新造同类 ButtonGroup 测试
- 新 `crates/liora-components/tests/divider_render.rs` 从公开 Divider builder 构造 labelled/plain/vertical/vertical-with-ignored-label，检查 400/160 logical px 与 light/dark/light 往返的真实 painted quads、标签背景几何和实际 FocusHandle traversal；不调用 Divider 私有 helper
- 首次 `render-probe.log` 1 PASS，有新增 unused AppContext import warning；删除该 import 而非 suppression，抽出 geometry/surface 断言并按实际 x 排序，最终 `corrected-green.log`/`restored-green.log` 均 1 PASS、无该测试新增 warning；未发现产品 bug
- `mutation-receipt.json`：生产临时改为 light-only border 后暗色绘制 0 条而非 2 条、临时移除 labelled branch 后 1 条而非 2 条；两轮真实 RED/exit 101，finally 精确恢复 parent Divider 源码，之后 test GREEN；临时 mutant 不进入提交
- `workspace.log` 合计 1636 PASS/0 FAILED/5 ignored，含实际 Gallery ButtonGroup dispatch；`all-target.log` check exit 0；`verification.json` 绑定 test/production/log SHA 并确认 Divider 与 parent byte-identical；`test-safety.json` 无 unchecked exit/suppression
- `code-review.txt` 独立 APPROVE，无新增 findings，审查者核对 test/production/log hash、quad scale、text_bg 与排序语义；本次仅 test-only，未新增生产覆盖率数字，不把 160 logical px 容器等同真实窗口 resize，不验证 exact label content/text foreground/glyph raster/full clipping/HIDPI/物理 native/读屏/跨平台；实际 focus_next/focus_prev 不冒充物理 Tab 或 Enter/Space dispatch，缺失 pinned Clippy/其他文件既有 warning 不隐瞒或绕过
- 已以 `03ba6b44b55c56a434697bf2007e65980ac2a167` 正常快进推送至授权 origin/main，远端 SHA 已确认；随后 CheckboxGroup/RadioGroup，完整组件行保持正在做
- 本批 owned target 与空 build parent 检查后移除：12,974 files、`12,248,765,325` logical bytes（不是实际释放空间计量）；`cache-cleanup.json` 保留目录/所有权/删除收据；日志/原始生产源码/失败 mutant 证据、旧 frozen packet、主工作区与未知 cache 保留

## Appendix L：CheckboxGroup/RadioGroup public renderer 状态与调用方绘制

- `e831a14c` 已发布到 `fix/command-palette-group-renderers-20261214`，未推送至 main。发布前 `group_renderers` 1 passed，提交和推送回执见 `/home/neo/liora-claude-reaudit-20261208/prior-delivery-inventory.aaPZBB1v/publication-receipt.json`。

- Scoped 完成时间 `2026-12-13 19:02:00 +08:00`；这是 test-only bounded GPUI TestWindow 证据，不关闭完整 CheckboxGroup/RadioGroup、native、平台、读屏或 IME 验收
- 证据目录 `/tmp/liora-group-renderers-20261213-5dotstfn/`；本批 owned build root `/home/neo/liora-group-renderers-20261213.7dj9imyf/`；required logs、source snapshots、mutation receipt、verification、test-safety 保留
- 新 `crates/liora-components/tests/group_renderers.rs` 仅使用 public constructors/builders/renderer contexts、retained entities、实际 debug bounds、simulate click、painted quads 和 public FocusHandle；CheckboxGroup/RadioGroup 各覆盖 vertical/horizontal/button，enabled 与 disabled 实例并存，初始 index 1，duplicate labels 防止按文本误定位
- renderer 保存每个 option index 的最新 `index/label/selected/disabled` metadata；调用方返回稳定 debug selector 与四态自定义背景，测试以 scaled 实际 bounds 匹配 painted quad；选择 enabled index 0 后分别断言 Checkbox `[0,1]`、Radio `0` 单次 callback，metadata 与绘制更新；点击 disabled option 不改变状态或 callback；Tab 后 metadata/paint 保持，after FocusHandle 获得焦点
- 首次 probe 因测试 helper 将 borrowed selector 传入要求 `'static` 的 `debug_bounds` 而编译失败，改为 `'static` selector 后 corrected probe 1 PASS；无产品代码修改
- `mutation-receipt.json`：selected 与 disabled 两字段分别对 CheckboxGroup/RadioGroup 注入错误值，共 4 mutant，均为真实行为断言 RED、0 PASS/1 FAILED、exit 101；finally 精确恢复两份生产源；恢复后 1 PASS
- `workspace.log` 1637 PASS/0 FAILED/5 ignored；`all-target.log` check exit 0；`cargo fmt --check`、`git diff --check`、CTX validate 和新增测试 unchecked-exit/suppression scan 通过；workspace 既有 manifest unused-dependency warnings 保留，未用 suppression 绕过
- `verification.json` 绑定新增测试 SHA `3e77f00acc94e871c0799cd60083faabafe0f85965f55a9557f2aa79f958b1a3` 与两份生产源恢复 SHA；当前没有新增 production coverage 数字
- Radio `focused` public doc 与实现跨布局存在语义歧义：本批只验证 selected/disabled/index/label，不把当前差异固化为新契约；物理 Tab/Enter/Space、native raster、平台/IME/读屏与全组件行保持开放

## Appendix M：Statistic、Kbd、Layout 双应用原生验收

- 附录 F 的侧栏观察器固定要求 80px。搜索 Layout 时，Layout 和 DockLayout 各占一组，每组由 30px 标题和 50px 按钮组成。修正后按两组 160px 检查，Statistic、Kbd 保持一组 80px。逐项核对名称、角色、身份、顺序、选中状态和可见边界，见本轮包 `observer.patch`。
- 前轮 `displays-20261214T174119-979766` 在 `2026-12-14 17:46:59 +08:00` 结束。Gallery 首个 `Statistic/1568/light` 在输入搜索文本前未通过 `display_runtime.py:121` 的 `keyboard-us` 断言，其余 14 项未执行。Docs 15 项通过。应用均退出 0，launcher、runner、联合结果与严格清理均为 1。保留 `/tmp/ld-displays-20261214T174119-979766/scene-accounting.json`，SHA-256 `333271fe83a520d65b2d14b7841ac6995dd3c087286bd27b6016e8e2175b30db`。Docs 覆盖了共享远程命令日志，Gallery 原始输出已丢失，XIM 启动竞态仍属推测。
- 新包在启动 Gallery 前限时等待 `@server=fcitx`，用 XRes 核对属主 PID、进程存活及启动时间，按应用分开记录命令。保留焦点检查与严格的 `keyboard-us` 断言。仅修正外部观察器和运行环境，未改 SDK，复用前轮源码和双应用 ELF。
- 本轮包 `/tmp/liora-layout5-tu8otysP/` 的 `offline-tests.json` 记录 71 项通过，独立核对 157/157 个文件。一次授权 `ready-manifest.json` SHA-256 `24ae3675e094cf1ebbf591cee08447132a6508ca7c8504938c0eefff26a8e398`。`displays-20261214T182051-1110349-summary.json` 确认源码、ELF、观察器和字体输入均未变化。
- 本轮目录 `/tmp/ld-displays-20261214T182051-1110349/`。`evidence/fcitx5-xim-preflight.json` 记录私有显示 `:2` 的属主 `0x400001`，PID `1110711`，启动时钟 `63620176`。`evidence/{gallery,docs}-fcitx5-remote.jsonl` 各有 15 组 `-s keyboard-us`、`-c`、`-n`，命令均退出 0，30 次查询均为 `keyboard-us`。
- `result.json` 和 `evidence/{gallery,docs}-displays-result.json` 记录 Gallery、Docs 各 15/15 PASS，应用与联合结果退出 0。`/tmp/ld-displays-20261214T182051-1110349.closure.json` 记录 runner 和严格清理均退出 0，无残留进程或套接字，launcher 退出 0。
- 本轮独立分项收据 `/tmp/ld-displays-20261214T182051-1110349/scene-accounting.json`，SHA-256 `0b14feba9fc7d9c51eb780e775951cb51c5a8f495916f00886e98dc698e862cb`。下表仅计本轮，每格对应 `evidence/<应用>-displays-<页面>-<宽度>-<主题>-complete.json`。

| 页面 / 宽度 / 主题 | Gallery | Docs |
|---|---|---|
| Statistic / 1568 / light | PASS | PASS |
| Statistic / 1568 / dark | PASS | PASS |
| Statistic / 1568 / light-return | PASS | PASS |
| Statistic / 1024 / light | PASS | PASS |
| Statistic / 1024 / dark | PASS | PASS |
| Kbd / 1568 / light | PASS | PASS |
| Kbd / 1568 / dark | PASS | PASS |
| Kbd / 1568 / light-return | PASS | PASS |
| Kbd / 1024 / light | PASS | PASS |
| Kbd / 1024 / dark | PASS | PASS |
| Layout / 1568 / light | PASS | PASS |
| Layout / 1568 / dark | PASS | PASS |
| Layout / 1568 / light-return | PASS | PASS |
| Layout / 1024 / light | PASS | PASS |
| Layout / 1024 / dark | PASS | PASS |

合计 30 PASS、0 FAILED、0 NOT_EXECUTED。范围限 Linux 私有 Xwayland 下的原生输入、AT 状态与截图像素检查。完整组件、物理 IME、真实读屏、性能与跨平台验收仍开放。

## 更新记录

| 时间 | 更新 |
|---|---|
| `2026-12-12 20:10:32 Asia/Shanghai` | 建立本期清单，收录已发布证据、deferred proposal、native 失败、暂停项和组件逐项覆盖范围 |
| `2026-12-12 20:54 Asia/Shanghai` | 将复验矩阵全部 140 个控件展开为独立状态/完成时间/证据/下一步行；补录 `clipboard`；拆分 Markdown、MarkdownView、MarkdownEditor 与 PDFReader 暂停项；收紧完成定义 |
| `2026-12-12 21:31:02 +08:00` | CommandPalette proposal 按独立 review 建议完成最小稳定回归；P0-01 与 `COMP-032` 分别记录 `✅ 已完成`；保留 GPUI 测试窗口边界，不宣称物理 native 验收 |
| `2026-12-12 22:06:59 +08:00` | 清单与 CommandPalette regression 以 focused commit `71258525c55d74391cccddec8d5a290774afff01` 正常快进推送至授权 origin/main；修正已发布 main 指针；主工作区 WIP 未纳入 |
| `2026-12-13 00:11:49 +08:00` | Transfer measured-bounds regression 与 selector/panel refactor 以 `c42b15e7` 正常快进推送；P0-02 与 `COMP-132` scoped seam 分别记为完成，保留 GPUI TestWindow 与 Clippy 环境边界；主工作区 WIP 未纳入 |
| `2026-12-13 13:38 +08:00` | P0-04/P0-05、Kbd/Statistic 行改为正在做；Appendix C 根据 retry2 receipt 逐项入账 10 PASS/2 FAILED/18 NOT_EXECUTED，并保留前景端点不保证、稀疏字形误接收和独立 review 的证明缺口；30-slot/源码 manifest/双 ELF hash 对照、CTX validate、diff check 通过；未关闭联合验收，未提交推送 |
| `2026-12-13 14:12 +08:00` | 追加外部 public raster probe 的首次 font lookup 失败、源码 fallback 修正与受限 PASS，记录独立 raw raster 候选、20 keycap 离线匹配与 actual-capture negative 结果；明确 gamma/environment/字体身份和 reviewer Clippy blocker，P0-04/P0-05 仍正在做；无新 native attempt、无产品改动、未提交推送 |
| `2026-12-13 14:49 +08:00` | 新 raster 合同经 48 offline methods 与独立 review 后执行一次 paired native；真实 driver starttime 字符串与 observer int-only schema 不一致，2 个应用前置失败、0 PASS/0 FAILED 场景/30 NOT_EXECUTED，Appendix D 单独逐项入账；source/ELF/observer/font 未变且无 live/socket 残留，但总 gate FAILED；原 one-shot 保留，新候选修正 schema；P0-04/P0-05 未完成，未提交推送 |
| `2026-12-13 15:16 +08:00` | Appendix E 逐项记录 raster2 的 12 PASS/2 FAILED/16 NOT_EXECUTED；Kbd 暗色圆角观察器失败保留，不作为产品缺陷定论；新 raster3 基于 GPUI 两次 quad 原始 alpha 的 55 offline methods PASS，独立 delta review 无阻塞，尚无新 native 或联合验收；仅更新清单，无产品改动、未提交推送 |
| `2026-12-13 15:31 +08:00` | Appendix F 独立记录 raster3 同轮 20 PASS/2 FAILED/8 NOT_EXECUTED；Statistic/Kbd 全五变体均通过，但 Layout sidebar spacing observer 失败，总 gate FAILED；用户要求“继续 下一批”，P1-01/Input/Textarea 改为正在做，旧批未验收不伪关闭，保留所有失败证据；主工作区未改，尚无本批提交推送 |
| `2026-12-13 15:55:06 +08:00` | P1-01a bounded 修复完成：max_length/filter 拒绝删除保持锚点，12 组 dispatch；旧逻辑恢复后两条均 RED、精确恢复后 GREEN，最终组件 1089/0/1、工作区 1627/0/5、all-target check 0；general/security review 无新增阻塞，专用 Rust/Clippy gate 因工具缺失未完成；Appendix G 记录含测试行覆盖与失败 release 轮次，完整 Input/Textarea/IME/native 与 P0 联合 gate 不伪关闭；后续以 `3fa4eef7` 正常快进推送，远端 SHA 已确认；owned target 清理收据已保存；当前 NavigationMenu，下一控件 Timer |
| `2026-12-13 16:08:33 +08:00` | P1-02a 测试加固完成：三模式 held Space 跨焦点不误激活，同名异 ID 回调归属正确；首次新增测试即 GREEN，不改产品逻辑；scoped 7/0/0、工作区 1628/0/5、all-target check 0，独立 code review APPROVE；移除触及 fixture 的 unchecked exits，Appendix H 保留完整 native/主题/平台与 measured-pointer 边界；下一控件 Timer |
| `2026-12-13 16:19 +08:00` | P1-03a Timer shared caller 完成态键盘测试加固完成：禁用 stop 跳过、Reset 后 Start/Pause、focus 与 factory 次数；Gallery 3 PASS、Docs 共享副本 12 PASS、工作区 1633/0/5、all-target check 0，独立 review APPROVE；生产 prefix 不变，清理 fixture unchecked exits；Appendix I 明确不宣称真实等待归零/native 或完整 Timer 验收；随后 `332c239a` 正常快进推送，远端 SHA 已确认，owned target 已清理 |
| `2026-12-13 16:36:34 +08:00` | P1-04a 完成：Slider no-left move 清除旧拖拽，两个 mutant 被真实断言杀死、精确恢复后 25 scoped PASS；Collapse accordion 关闭正文退出 Tab 顺序的测试首次 GREEN、不改其产品逻辑；workspace 1635/0/5、all-target 0、LLVM 改动 handler 12/12 regions，独立 general/security 无新增阻塞；Appendix J 保留 coverage/Clippy/native/取消触发边界，完整行继续正在做；随后 `1704c112` 正常快进推送、远端 SHA 已确认，owned targets 清理 |
| `2026-12-13 16:50:34 +08:00` | P1-05a Divider test-only 完成：四种公开构造×两个容器宽度×light/dark/light，共 1 integration method/6 states PASS；两个错误变体 RED、精确恢复 GREEN；workspace 1636/0/5、all-target 0、独立 code review APPROVE；无产品 bug/产品改动/全组件 native 声明，Appendix K 保留 scope；下一批 CheckboxGroup/RadioGroup |
| `2026-12-13 19:02:00 +08:00` | P1-06a CheckboxGroup/RadioGroup bounded test-only 完成：三布局×enabled/disabled public renderer metadata、caller-owned painted quad、measured click/callback、disabled no-op 和 focus transfer；4 metadata mutants RED、精确恢复 GREEN；workspace 1637/0/5、all-target 0、fmt/CTX/diff/safety checks 通过；无产品改动/Radio focused 策略或 native 声明；下一控件 Segmented |
| `2026-12-14 17:20:57 +08:00` | `e831a14c` 和 `141e4152` 已推送到修复分支。补录 P0-03 两应用历史边框诊断。附录 F 联合验收仍为 FAILED。 |
| `2026-12-14 18:28:43 +08:00` | P0-04 完成。修正外部侧栏观察器和 XIM 启动检查后，Linux 双应用同轮 30/30 通过。附录 M 保留前轮 15/1/14 失败记录。 |
| `2026-12-14 18:30:55 +08:00` | P0-05 完成。附录 M 逐项核对 30 份独立场景收据，更新 P1-05 和 Divider、Kbd、Statistic 行，保留完整组件待验范围。 |
| `2026-12-14 18:41:43 +08:00` | P1-06b 完成。Segmented 双实例选择、焦点轮廓和回调隔离通过 GPUI TestWindow 验证。仅新增测试，COMP-099 原生与平台验收仍在进行。 |

后续每次完成一项，必须在对应行写入 `✅ 已完成`、真实完成时间、提交 SHA 或 receipt 路径，并在更新记录追加一行
