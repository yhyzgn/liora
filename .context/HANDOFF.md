# Liora 会话交接 · 2027-01-02

## 1. 当前总目标与验收标准

按用户要求全面完成[计划 001](plans/001_liora_macos_controls.md)与[任务 002](tasks/002_controls_baseline.md)，以现代 **macOS Liquid Glass** 与 **Windows 11 Fluent Design System** 灵动视觉规范为导向，在官方纯原生 GPUI 0.3.0 (`17109f07a5a7f75b484de73404341b40497c957a`) 上完成全部历史审计、缺陷修复、剩余控件交付、三态树形复选框、`AreaChart` 极端堆叠修复与全工作区门禁验收。

## 2. 已完成改动清单（`c6aab69c..HEAD`，共 35 个已推送提交）

- **全量独立审计与矩阵**：完成 138 个模块、官方 GPUI 0.3 升级、GitHub Issues #1–#16、焦点外框与内存/监听泄漏的独立审查，完整矩阵持久化在 [gpt-audit-matrix.md](research/gpt-audit-matrix.md)。
- **H 组剩余 11 项全部完成并推送**：`Timeline` (`ed7ad6be`)、`Tag`/`TagFlow` (`e6455355`)、`Badge` (`8abaa9c1`)、`Statistic` (`422061b0`)、`Timer` (`7ef286c7`)、`Avatar` (`6957090d`)、`Image` (`1f47fa8f`)、`Preview` (`3c1d3634`)、`Carousel` (`05b613c2`)、`QRCode` (`73310045`)、`Watermark` (`2efea2ee`)。
- **I 组可视化 12 项全部完成并推送 + 极端堆叠专项修复**：`Chart`/`ChartScale`/`ChartShape` (`be8dfabb`)、`LineChart`/`AreaChart`/`BarChart`/`CandlestickChart` (`b3fd890b`)、`PieChart`/`RingChart`/`Sparkline`/`HeatBar`/`SegmentRatioBar`/`SignalMeter` (`66494ee7`)、`AreaChart` 有限极端堆叠科学计数法格式化与 5 点多斜率波形修复 (`6a5e27b2`)。
- **J 组工作台 6 项全部完成与复验**：`Composer` (`92c39361`)、`Transcript` (`948642d1`)、`Terminal` (`8a41fd8a`)，`DiffView`/`CodeBlock`/`CodeEditor` 56 项回归全绿。
- **P0/P1/P2 历史缺陷与交互性能清零**：`Pagination` 循环泄漏与每帧风暴 (`d07632d9`)、`InputNumber` 监听泄漏 (`7a4f929d`)、全仓 `.focus_visible` 扫尾 (`c7c9fb90`)、点击过滤与布局修复 (`afb4d1de`)、`crates/` 下 `#[allow(...)]` 全面清零 (`cc4ef1ae`)、`CommandPalette` 排序缓存与释放提交 (`12276a67`)、`SearchableList`/`VirtualizedTable`/`NavigationMenu` 释放提交 (`69aa759a`)、`Loading` 场景时钟旋转 (`63474e6f`)、`VirtualizedTree` 键盘导航与焦点 (`3a960567`)、`ButtonGroup`/`DropdownButton`/`FormItem`/`RadioGroup`/`LayoutHelpers` (`9376af0e`)、`Select::searchable` 去双克隆与视口翻转 (`d2abeccd`, `712eee25`)。
- **macOS Liquid Glass + Win11 Fluent Design 材质体系**：`liora-theme` 新增 `GlassSurfaceKind` / `GlassSurface` / `Theme::glass_surface` 并覆盖 `Popover`、`CommandPalette`、`Dialog`、`Drawer`、`Select::searchable`、`Cascader`、`TreeSelect` (`60abd52c`, `d2abeccd`, `bd3c166c`)。
- **三态树形复选框与 `Checkbox` 三态**：`TreeCheckState`、`TreeCheckStrategy::{All, AllWithHalfChecked, LeafOnly, ParentWhenAllSelected, Independent}` 与 `half_checked_keys()` 统一落地 `Tree`/`VirtualizedTree`/`TreeSelect` 及三页 Gallery 演示 (`d9f02cf7`)；`Checkbox` 新增 `indeterminate(bool)` / `Toggled::Mixed` (`bd3c166c`)。

## 3. 已运行验证与真实结果

- `cargo fmt --all --check`、`git diff --check`：通过。
- `cargo check --locked --workspace --all-targets`、`cargo check --locked -p liora-components --no-default-features`、`cargo check --locked -p liora-docs --bin check_snippets`：全部通过、零警告。
- `python3 scripts/control_inventory.py --check` & `test_control_inventory.py`：8/8 通过。
- `cargo run --locked -p xtask -- package validate`：`packaging layout OK`。
- `cargo test --locked --workspace` 与 `cargo test --locked -p liora-docs --bin liora-docs`（119 passed, 0 failed, 1 ignored）：全部通过。
- 红线核查：`git grep '#\[allow(' crates/` 0 命中；`cargo tree --locked -p liora-gallery` 0 个 `gpui_web`；`third_party/` 清空；`target/issue-{4,14,15}` 完整保留；GitHub 开放 Issue 为 0。

## 4. 未完成事项与环境边界

- 当前 Linux + Xvfb/KWin 虚拟环境无法直接实测：macOS 真机、Windows 真机、VoiceOver、真实物理触控板、物理 60/120 Hz 显示呈现与真机 GPU 耗时。
- 长期架构/增量可选优化项（不阻塞当前基线）：`PortalLayer` 按窗口隔离队列（多窗口并发门户场景）、`Upload`/`Backtop` 剩余两处提示文案国际化词表扩展、以及在真实 macOS/Windows 设备上补采跨平台 release 帧率。
- 后置范围：`markdown`、`markdown_editor`、`markdown_view`、`pdf_reader` 按计划 001 保持后置，现有回归全部通过未破坏兼容性。

> 本轮计划 001 在当前 Linux 环境下可执行工作已全部验收并推送至 `origin/main`。如需继续，请在 macOS/Windows 真机上执行跨平台视觉/触控板/VoiceOver 实测，或开启 L 组（Markdown/PDF）与多窗口 `PortalLayer` 专项。

## 5. 关键约束与已排雷结论

- 官方 GPUI 0.3.0 固定修订 `17109f07a5a7f75b484de73404341b40497c957a` 与四项已接受的 Linux 限制见[迁移说明](../docs/gpui-latest-upgrade.md)。
- #5 已按用户授权统一 `Input::on_enter`/`set_on_enter` 与 `on_submit` 签名；保护 `target/issue-4`、`target/issue-14`、`target/issue-15`；保持 `crates/` 下 `#[allow(...)]` 为 0。
