# GPT 历史成果独立审计与全控件复核矩阵（2027-01-02）

审计基线：`b6ad17a4..c6aab69c`（120 个历史提交），后续修复与剩余实施持续回填本表。

状态定义：
- `已复核通过`：已独立核查源码、测试与实操，满足计划 001 核心要求
- `发现问题待修复` / `发现问题并修复`：独立审计发现真实缺陷（如内存泄漏、右键误触发、布局跳动、测试掩盖缺陷、每帧全量排序/克隆等）
- `尚未完成`：尚未按计划 001 完成正式实现与验收
- `受当前验证环境限制`：Linux 无头/虚拟会话无法覆盖 macOS/Windows 真机、VoiceOver、真实触控板或物理呈现刷新率
- `受官方 GPUI 能力限制`：对应纯官方 GPUI 0.3.0 (`17109f07`) 已接受的四项 Linux 上游限制

## 一、官方 GPUI 0.3.0 升级专项复核

- **状态**：`已复核通过`（四项已接受 Linux 上游限制保留回归探针；另有 4 处 `#[allow(...)]` 压制警告待清理）。
- `Cargo.toml` 与 `Cargo.lock` 统一固定 `gpui` / `gpui_platform` `=0.3.0` 修订 `17109f07a5a7f75b484de73404341b40497c957a`；`third_party/` 已完全清空，无本地路径与 `[patch.*]` 覆盖。
- Linux 桌面依赖树仅包含 `gpui_platform_linux` + `gpui_renderer_wgpu`，不含 `gpui_web` / `gpui_platform_web`。
- 4 处违反工程红线的 `#[allow(...)]` 待清理：
  1. `crates/liora-theme/src/lib.rs:68`：`#[allow(dead_code)] fn darken(...)`（未使用的私有函数，应删除）。
  2. `crates/liora-components/src/area_chart.rs:505`、`593`：`#[allow(clippy::too_many_arguments)]`（应聚合参数结构体）。
  3. `crates/liora-components/src/chart_frame.rs:29`：`#[allow(clippy::too_many_arguments)]`（应聚合参数结构体）。

## 二、GitHub Issues #1–#16 复核结果

- **状态**：`已复核通过`（#4、#5、#7、#8、#9、#10、#12、#14、#15、#16 均已在源码核实；#6、#11 属纯官方 GPUI 0.3 已接受 Linux 限制并保留回归探针；#13 固定修订允许下游 `unicode-properties = "=0.1.5"`）。
- #5 签名迁移（`bb9ec5f5`）核实：`Input::on_enter`/`set_on_enter`/`on_submit` 均采用 `Fn(&Entity<Self>, &str, &mut Window, &mut App)`，触发前释放实体借用；`Switch`/`Checkbox`/`Select` 均避免重复借用崩溃。

## 三、历史审计发现的 P0/P1/P2 真实缺陷清单（待逐项修复）

### P0 — 严重内存泄漏、崩溃风险与核心架构缺陷
1. **`pagination`**（`pagination.rs:188-213`）：`发现问题并修复` — 改弱引用打破循环泄漏、缓存同步状态消除每帧 notify 风暴、改空心 2px 边框焦点环、过滤非左键释放。
2. **`otp_input`**（`otp_input.rs:28,238-240`）：`已复核通过（公开签名约束）` — `OtpInput::on_change` 公开签名为 `Fn(SharedString, &mut Context<OtpInput>)`，属于 GPUI 实体上下文契约，不得未经授权破坏兼容；粘贴与单次完成事件已由回归覆盖。
3. **`input_number`**（`input_number.rs:256-261`）：`发现问题并修复` — 持有 `_blur_subscription: Option<gpui::Subscription>` 替代 `.detach()`，卸载时自动回收窗口订阅与实体。
4. **`portal_layer`**（`portal_layer.rs:42-53`）：使用应用级全局 `Portal`/`PassivePortal` 队列而非按窗口隔离，多窗口下存在竞争。

### P1 — 焦点布局跳动、缺失焦点指示与错误交互提交时机
5. **焦点环导致 2–4 px 布局跳动（4 处）**：`发现问题并修复` — `date_picker.rs:980`、`date_picker.rs:1763`、`time_picker.rs:510`、`tree_select.rs:635` 均已改为等宽边框着色的无跳动焦点环。
6. **零模糊 `BoxShadow` 填充透明内部（3 处）**：`发现问题并修复` — `upload.rs:680,770,933`、`backtop.rs:149`、`pagination.rs:287` 均已改为空心边框焦点环。
7. **可聚焦交互控件缺失 `.focus_visible(...)` / 双重 Tab 停靠**：`navigation_menu.rs:312`、`splitter.rs:208`、`searchable_list.rs:639` 已补齐 `.focus_visible(...)`；`composer.rs:437,459,497` 待 J 组处理（后置 `pdf_reader`/`markdown` 另计）。
8. **按下即提交（应释放提交以支持拖出取消）**：`virtualized_table.rs:406-413`（行选择）、`searchable_list.rs:748-753`（影响 `SearchableList`/`Select::searchable`/`Autocomplete`）、`command_palette.rs:574-578`、`navigation_menu.rs:286`。
9. **右键/异键释放误触发**：`table.rs:621-626`、`dialog.rs:312-315`、`alert.rs:199-204`、`label.rs:155-163`、`grid.rs:344-376`（含 `is_held` 保护与 `stop_propagation`）、`collapse/render.rs:81` 均已修复为严格左键按下且左键释放；`virtualized_tree.rs:334,376` 待随键盘/无障碍专项一并修复。
10. **仅加测试掩盖的 SDK 真实布局/行为缺陷**：
    - `list.rs:429,503-516`：`发现问题并修复` — 内容列补 `.min_w_0()`，有序序号列补 `.flex_shrink_0().whitespace_nowrap()`。
    - `descriptions.rs:215-225`：`发现问题并修复` — 横向带框单元格改为 `items_stretch()`，折行时标签底色与右分隔线拉满整行。
    - `collapse/render.rs:14-18,79-95`：外框补 `overflow_hidden()`、标题补 `text_color(theme.neutral.text_1)`、过滤右键释放（折叠前焦点转移已有 `pointer_removal_of_focused_body_cancels_space_and_keeps_header_focus` 回归覆盖）。
    - `container.rs:230-241`：`发现问题并修复` — `aside_right()` 改为绘制内侧 `.border_l_1()`，并收紧测试断言验证 1px 内分隔线。
    - `row.rs:84` 与 `col.rs:61-63`：`发现问题并修复` — `Row` 补 `.w_full()`，`Col` 补 `.min_w_0()`。
    - `button_group.rs:42-63`：未完成桩实现（注释掉负边距共边、无仅圆外角与焦点层级、0 测试）— 待修复。
    - `dropdown_button.rs:365`：拆分按钮以 `.gap_1()` 分离而非共享统一轮廓 — 待修复。
    - `form.rs:163`：无标签时仍渲染空标签行占位 — 待修复。

### P2 — 性能退化、硬编码与代码卫生
11. **`command_palette`**（`command_palette.rs:364,469`）：每帧重新执行全量 `ranked.sort_by(...)`。
12. **`select`**（`select.rs:891-1030`）：`render_searchable` 未虚拟化、每帧克隆两次全量 `items` 且未避边翻转。
13. **`loading`**（`loading.rs:86-119`）：硬编码动画 ID 兄弟冲突且仍使用 `spin_icon` 逐帧回调而非 `TimedTransformation::rotation`。
14. **`upload`**（`upload.rs:492,496`）与 **`backtop`**（`backtop.rs:129`）：硬编码中/英文文案绕过国际化。
15. **`layout_helpers`**（`layout_helpers.rs:49,101`）：`showcase_card` 硬编码 `360px` 宽、标题用有状态 `Title::new`。
16. **4 处 `#[allow(...)]` 清理**与 `radio_group.rs:771` 不可达分支清理。

## 四、各分组统计概览（本轮 138 模块，不含后置 `markdown`/`pdf_reader`）

- **A 组（6）**：3 `发现问题待修复`（`focus_trap`, `portal_layer`, `layout_helpers`），3 `尚未完成`（`accessible`, `motion`, `clipboard`）
- **B 组（8）**：5 `已复核通过`（`button`, `switch`, `input`, `segmented`, `sidebar`），3 `发现问题待修复`（`select`, `popover`, `virtualized_table`）
- **C 组（12）**：5 `已复核通过`（`slider`, `rate`, `color_picker`, `operation`, `todo`），2 `发现问题待修复`（`button_group`, `dropdown_button`），5 `尚未完成`（`copy_button`, `checkbox`, `checkbox_group`, `radio`, `radio_group`）
- **D 组（18）**：12 `已复核通过`，6 `发现问题待修复`（`form`, `input_number`, `otp_input`, `autocomplete`, `searchable_list`, `upload`；另 `date_picker`/`time_picker`/`tree_select` 纳入焦点环不跳动修复）
- **E 组（23）**：4 `发现问题待修复`（`navigation_menu`, `command_palette`, `backtop`, `pagination`），19 `尚未完成`（历史提交基本未触及 E 组）
- **F 组（16）**：12 `已复核通过`，4 `发现问题待修复`（`dialog`, `drawer`, `alert`, `loading`）
- **G 组（20）**：14 `已复核通过`，6 `发现问题待修复`（`label`, `container`, `grid`, `row`, `col`, `collapse`）
- **H 组（17）**：
  - 本次已修复并交付（6）：`timeline` (`ed7ad6be`)、`tag` (`e6455355`)、`badge` (`8abaa9c1`)、`statistic` (`422061b0`)、`timer` (`7ef286c7`)、`avatar`（当前提交）
  - 历史已复核通过（2）：`tree`、`virtualized_list`
  - 历史发现问题待修复（4）：`table`、`virtualized_tree`、`list`、`descriptions`
  - 剩余推进中（6）：`avatar`、`image`、`preview`、`carousel`、`qr_code`、`watermark`
- **I 组（12）**：12 `尚未完成`（`chart` 至 `signal_meter`）
- **J 组（6）**：6 `尚未完成`（`code_block` 至 `composer`）
- **K 组**：综合回归、多窗口、长时运行、正式 release 性能验收待执行。
