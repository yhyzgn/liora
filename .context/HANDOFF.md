# Liora 会话交接 · 2027-01-02

## 1. 当前总目标与验收标准

按用户要求全面完成[计划 001](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)，以现代 **macOS Liquid Glass** 与 **Windows 11 Fluent Design System** 灵动视觉规范为导向，在官方纯原生 GPUI 0.3.0 (`17109f07a5a7f75b484de73404341b40497c957a`) 上完成历史成果独立审计、缺陷修复、全部剩余控件实施、综合回归与性能验收。

## 2. 已完成改动清单

- **独立全量审计**：完成 138 个模块、官方 GPUI 0.3 升级、GitHub Issues #1–#16、焦点外框与内存/监听泄漏的独立审查，完整矩阵持久化在 [gpt-audit-matrix.md](research/gpt-audit-matrix.md)。
- **H 组剩余 11 项全部交付并推送**：`Timeline` (`ed7ad6be`)、`Tag`/`TagFlow` (`e6455355`)、`Badge` (`8abaa9c1`)、`Statistic` (`422061b0`)、`Timer` (`7ef286c7`)、`Avatar` (`6957090d`)、`Image` (`1f47fa8f`)、`Preview` (`3c1d3634`)、`Carousel` (`05b613c2`)、`QRCode` (`73310045`)、`Watermark` (`2efea2ee`)。
- **I 组可视化 12 项全部交付并推送**：`Chart`/`ChartScale`/`ChartShape` (`be8dfabb`)、`LineChart`/`AreaChart`/`BarChart`/`CandlestickChart` (`b3fd890b`)、`PieChart`/`RingChart`/`Sparkline`/`HeatBar`/`SegmentRatioBar`/`SignalMeter` (`66494ee7`)。
- **J 组工作台 6 项全部完成与复验**：`Composer` (`92c39361`)、`Transcript` (`948642d1`)、`Terminal` (`8a41fd8a`)，`DiffView`/`CodeBlock`/`CodeEditor` 56 项回归全绿。
- **P0/P1 历史缺陷修复与清零**：`Pagination` 循环引用与每帧重绘风暴 (`d07632d9`)、`InputNumber` 监听泄漏 (`7a4f929d`)、全仓 `.focus_visible` 布局跳动与零模糊阴影扫尾 (`c7c9fb90`)、点击过滤与排版布局批量修复 (`afb4d1de`)、`crates/` 下 `#[allow(...)]` 全面清零 (`cc4ef1ae`)。
- **K 组全工作区回归与文档盘点同步**：更新 `control-inventory.md`、修复 `apps/liora-docs/src/markdown.rs` 与 `simple_controls_render.rs` 中因历史改动滞后的断言。

## 3. 已运行验证与真实结果

- `cargo fmt --all --check` & `git diff --check`：通过。
- `cargo check --locked --workspace --all-targets` & `cargo check --locked -p liora-components --no-default-features` & `cargo check --locked -p liora-docs --bin check_snippets`：全部通过。
- `cargo test --locked -p liora-docs --bin liora-docs`：119 passed, 0 failed, 1 ignored。
- `cargo test --locked --workspace`：1,998 passed, 0 failed, 7 ignored。
- `python3 scripts/control_inventory.py --check` & `test_control_inventory.py`：8/8 通过。
- `cargo run --locked -p xtask -- package validate`：`packaging layout OK`。
- 环境边界：当前仅在 Linux + Xvfb 环境完成编译、单测、原生无头 GUI 实操与截图核验；macOS 真机、Windows、VoiceOver、真实触控板和物理刷新率无法在此环境直接实测。

## 4. 未完成事项与下一步第一条指令

1. **交互与性能缺陷批次 A**：修复 `CommandPalette`（缓存排序结果、改为 release 提交）、`SearchableList`/`VirtualizedTable`/`NavigationMenu`（点击释放提交与拖出取消）、`Loading`（迁移至场景时钟旋转与实例隔离动画 ID）、`VirtualizedTree`（键盘导航、焦点与非左键过滤）。
2. **macOS Liquid Glass + Win11 Fluent Design System 视觉升级与桩件完善批次 B**：在 `liora-theme` 与共享层落地半透明层次、1px 镜面高光边框、同心圆角与灵动微动效（含不透明/减动效回退），覆盖浮层与导航栏；补全 `ButtonGroup`、`DropdownButton`、`Form`、`Upload`/`Backtop` 国际化、`LayoutHelpers`、`RadioGroup`、`Select::searchable` 与 `PortalLayer` 按窗口隔离队列。
3. **最终 K 组发布态性能基准与全量验收报告**：运行 release 性能复验并输出涵盖 13 项交付标准的最终验收总结。

> 请先读取 AGENTS.md 和 .context/HANDOFF.md，核对 git 状态后从第 4 节第 1 项开始修复交互与性能缺陷批次 A，并按规范逐项验证、提交和推送。

## 5. 关键约束与已排雷结论

- 官方 GPUI 0.3.0 固定修订 `17109f07a5a7f75b484de73404341b40497c957a` 与四项已接受的 Linux 限制见[迁移说明](../docs/gpui-latest-upgrade.md)；保持 `third_party/` 为空，不引入 `gpui_web`。
- #5 已按用户授权统一 `Input::on_enter`/`set_on_enter` 与 `on_submit` 签名；不要重复实施 #6、#11、#13。
- 保护 `target/issue-4`、`target/issue-14`、`target/issue-15`；保持 `crates/` 下 `#[allow(...)]` 为 0。
- 新增/修改代码必须具备有意义的英文注释与 ≥2 行多行文档注释；每项验证通过后立即独立提交并推送 `origin/main`。
