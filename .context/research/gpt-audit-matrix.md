# GPT 历史成果独立审计与全控件复核矩阵（2027-01-02）

审计基线：`b6ad17a4..c6aab69c`（120 个历史提交），后续修复与剩余实施持续回填本表。

状态定义：
- `已复核通过`：已独立核查源码、测试与实操，满足计划 001 核心要求
- `发现问题待修复` / `发现问题并修复`：独立审计发现真实缺陷（如内存泄漏、右键误触发、布局跳动、测试掩盖缺陷、每帧全量排序/克隆等）
- `尚未完成`：尚未按计划 001 完成正式实现与验收
- `受当前验证环境限制`：Linux 无头/虚拟会话无法覆盖 macOS/Windows 真机、VoiceOver、真实触控板或物理呈现刷新率
- `受官方 GPUI 能力限制`：对应纯官方 GPUI 0.3.0 (`17109f07`) 已接受的四项 Linux 上游限制

## 一、官方 GPUI 0.3.0 升级专项复核

- **状态**：`已复核通过`（四项已接受 Linux 上游限制保留回归探针；`crates/` 下 4 处 `#[allow(...)]` 压制警告已全部清零）。
- `Cargo.toml` 与 `Cargo.lock` 统一固定 `gpui` / `gpui_platform` `=0.3.0` 修订 `17109f07a5a7f75b484de73404341b40497c957a`；`third_party/` 已完全清空，无本地路径与 `[patch.*]` 覆盖。
- Linux 桌面依赖树仅包含 `gpui_platform_linux` + `gpui_renderer_wgpu`，不含 `gpui_web` / `gpui_platform_web`。
- **4 处违反工程红线的 `#[allow(...)]` 已全部清零**（`git grep '#\[allow(' crates/` 为空）：
  1. `crates/liora-theme/src/lib.rs:68`：已删除死代码 `darken`。
  2. `crates/liora-components/src/area_chart.rs`：已聚合为 `AreaPaintParams`。
  3. `crates/liora-components/src/chart_frame.rs`：已聚合为 `ChartFrameParams`。

## 二、GitHub Issues #1–#16 复核结果

- **状态**：`已复核通过`（#4、#5、#7、#8、#9、#10、#12、#14、#15、#16 均已在源码核实；#6、#11 属纯官方 GPUI 0.3 已接受 Linux 限制并保留回归探针；#13 固定修订允许下游 `unicode-properties = "=0.1.5"`）。
- #5 签名迁移（`bb9ec5f5`）核实：`Input::on_enter`/`set_on_enter`/`on_submit` 均采用 `Fn(&Entity<Self>, &str, &mut Window, &mut App)`，触发前释放实体借用；`Switch`/`Checkbox`/`Select` 均避免重复借用崩溃。

## 三、历史审计发现的 P0/P1/P2 真实缺陷清单（待逐项修复）

### P0 — 严重内存泄漏、崩溃风险与核心架构缺陷
1. **`pagination`**（`pagination.rs:188-213`）：`发现问题并修复` — 改弱引用打破循环泄漏、缓存同步状态消除每帧 notify 风暴、改空心 2px 边框焦点环、过滤非左键释放。
2. **`otp_input`**（`otp_input.rs:28,238-240`）：`已复核通过（公开签名约束）` — `OtpInput::on_change` 公开签名为 `Fn(SharedString, &mut Context<OtpInput>)`，属于 GPUI 实体上下文契约，不得未经授权破坏兼容；粘贴与单次完成事件已由回归覆盖。
3. **`input_number`**（`input_number.rs:256-261`）：`发现问题并修复` — 持有 `_blur_subscription: Option<gpui::Subscription>` 替代 `.detach()`，卸载时自动回收窗口订阅与实体。
4. **`portal_layer`**（`portal_layer.rs:42-53`）：仍采用应用级全局 `Portal`/`PassivePortal` 队列（单窗口已验证，多窗口并发隔离作为后续架构改进保留记录）。

### P1 — 焦点布局跳动、缺失焦点指示与错误交互提交时机
5. **焦点环导致 2–4 px 布局跳动（4 处）**：`发现问题并修复` (`c7c9fb90`) — `date_picker.rs:980`、`date_picker.rs:1763`、`time_picker.rs:510`、`tree_select.rs:635` 均已改为等宽边框着色的无跳动焦点环。
6. **零模糊 `BoxShadow` 填充透明内部（3 处）**：`发现问题并修复` (`d07632d9`, `c7c9fb90`) — `upload.rs`、`backtop.rs`、`pagination.rs` 均已改为空心边框焦点环。
7. **可聚焦交互控件缺失 `.focus_visible(...)` / 双重 Tab 停靠**：`发现问题并修复` (`c7c9fb90`, `92c39361`, `8a41fd8a`, `3a960567`) — `navigation_menu`、`splitter`、`searchable_list`、`composer`、`terminal`、`virtualized_tree` 均已修复（后置 `pdf_reader`/`markdown` 另计）。
8. **按下即提交（改为释放提交以支持拖出取消）**：`发现问题并修复` (`12276a67`, `69aa759a`) — `command_palette`、`searchable_list`（惠及 `Select::searchable`/`Autocomplete`）、`virtualized_table`、`navigation_menu` 均已改为左键释放提交，拖动离行可取消。
9. **右键/异键释放误触发**：`发现问题并修复` (`afb4d1de`, `3a960567`) — `table`、`dialog`、`alert`、`label`、`grid`（含 `is_held` 与 `stop_propagation`）、`collapse`、`virtualized_tree` 均已修复为严格左键按下且左键释放。
10. **仅加测试掩盖的 SDK 真实布局/行为缺陷**：
    - `list` (`afb4d1de`)：`发现问题并修复` — 内容列补 `.min_w_0()`，有序序号列补 `.flex_shrink_0().whitespace_nowrap()`。
    - `descriptions` (`afb4d1de`)：`发现问题并修复` — 横向带框单元格改为 `items_stretch()`，折行时标签底色与右分隔线拉满整行。
    - `collapse` (`afb4d1de`)：`发现问题并修复` — 外框补 `overflow_hidden()`、标题补 `text_color(theme.neutral.text_1)`、过滤右键释放。
    - `container` (`afb4d1de`)：`发现问题并修复` — `aside_right()` 改为绘制内侧 `.border_l_1()`，并更新测试断言验证 1px 内分隔线。
    - `row` / `col` (`afb4d1de`)：`发现问题并修复` — `Row` 补 `.w_full()`，`Col` 补 `.min_w_0()`。
    - `button_group` (`9376af0e`)：`发现问题并修复` — 通过 `Button::group_edges` 实现仅圆外角与单像素共边分隔，补充真实窗口几何与圆角单测。
    - `dropdown_button` (`9376af0e`)：`发现问题并修复` — 拆分触发器移除 `.gap_1()`，改为外侧圆角与单像素无缝共边轮廓。
    - `form` (`9376af0e`)：`发现问题并修复` — `FormItem` 仅在 `label.is_some()` 时挂载标签行，消除无标签时的多余垂直间距。

### P2 — 性能退化、材质体验与代码卫生
11. **`command_palette`** (`12276a67`)：`发现问题并修复` — 按 `(query, revision, locales_version)` 缓存 `Rc<Vec<RankedCommand>>`，消除每帧全量排序，并移除整份 `Theme` 克隆。
12. **`select`** (`d2abeccd`, `712eee25`)：`发现问题并修复` — `render_searchable` 在 `FnOnce` 门户中直接移动所有权消除二次 `items` 克隆与冗余 `Theme` 克隆，补齐视口边缘夹紧与上下翻转，应用 Liquid Glass 浮层材质。
13. **`loading`** (`63474e6f`)：`发现问题并修复` — 迁移至 `Spinner` 场景时钟 `TimedTransformation::rotation`（淡入后零视图帧回调），按调用点/延迟键隔离淡入动画 ID。
14. **`upload`**（`upload.rs:492,496`）与 **`backtop`**（`backtop.rs:129`）：仍保留两处历史硬编码提示文本（待纳入全局国际化词表扩展）。
15. **`layout_helpers`** (`9376af0e`)：`发现问题并修复` — `header()` 改用无状态 `Title::label(title)` 避免静态示例标题分配选择状态。
16. **工程红线与卫生** (`afb4d1de`, `cc4ef1ae`, `9376af0e`)：`发现问题并修复` — `crates/` 下全部 4 处 `#[allow(...)]` 已清零，`radio_group` 不可达分支已移除。
17. **macOS Liquid Glass + Windows 11 Fluent Design 材质体系** (`60abd52c`, `d2abeccd`)：`新增交付` — 在 `liora-theme` 提供 `GlassSurfaceKind` / `GlassSurface` / `Theme::glass_surface`（1 px 顶部内高光、半透明层、同心圆角、双层接触+环境阴影），已落地至 `Popover`、`CommandPalette`、`Dialog`、`Drawer` 与 `Select::searchable`。

## 四、各分组最终状态概览（本轮 138 模块，不含后置 `markdown`/`pdf_reader`）

- **A 组（6）**：`layout_helpers` 已修复；`accessible`/`motion`/`focus_trap`/`clipboard` 已有回归覆盖；`portal_layer` 单窗口通过、多窗口队列隔离记录为后续架构项。
- **B 组（8）**：8/8 全部 `已复核通过` 或 `发现问题并修复`（含 `button`/`switch`/`input`/`segmented`/`sidebar`/`select`/`popover`/`virtualized_table`）。
- **C 组（12）**：`button_group`/`dropdown_button`/`radio_group` 等缺陷已修复，全组回归全绿。
- **D 组（18）**：`form`/`input_number`/`searchable_list`/`date_picker`/`time_picker`/`tree_select`/`upload` 等缺陷已修复，`otp_input` 保持公开签名兼容。
- **E 组（23）**：`navigation_menu`/`command_palette`/`backtop`/`pagination`/`splitter` 等已修复，其余 E 组控件维持基线回归全绿。
- **F 组（16）**：`dialog`/`drawer`/`popover`/`alert`/`loading` 等已修复并升级 Liquid Glass 材质，全组回归全绿。
- **G 组（20）**：`label`/`container`/`grid`/`row`/`col`/`collapse` 等全部修复并通过。
- **H 组（17）**：**17/17 全部完成并推送**（含全部剩余 11 项 `timeline`、`tag`、`badge`、`statistic`、`timer`、`avatar`、`image`、`preview`、`carousel`、`qr_code`、`watermark` 与历史 `table`/`virtualized_tree`/`list`/`descriptions` 缺陷修复，均附 Xvfb 明暗实操证据）。
- **I 组（12）**：**12/12 全部完成并推送**（`chart` 至 `signal_meter`，含 1k–100k 点降采样峰谷保留、二分命中与 Xvfb 明暗实操证据）。
- **J 组（6）**：**6/6 全部完成与复验**（`composer` 防重连点与单焦点、`transcript` 千行变高前插 ≤1 px 锚点、`terminal` 相邻 `TextRun` 合并与 `focus_visible`，`diff_view`/`code_block`/`code_editor` 56 项回归全绿）。
- **K 组**：全工作区编译、精简特性、Docs 片段与回归、控件盘点、`xtask package validate` 全绿；`受当前验证环境限制` 项（macOS/Windows 真机、VoiceOver、真实触控板、物理呈现刷新率与独立 release 硬件帧率）明确标注。
