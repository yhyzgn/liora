# VirtualizedList

`VirtualizedList` 是 Liora 的原生虚拟列表控件，用于长文档、大量行项目或复杂组件流。它封装 GPUI `ListState`，只渲染当前可见区域和少量 overdraw 内容，并内置 Liora 自举滚动条。

## 虚拟化性能表现

千行示例在 320 px 视口两侧各预渲染 96 px。调用 `list_state().with_uniform_item_height(px(88.))` 给未测量的行设置高度估计，GPUI 会逐行换成实测高度。设置 `set_overdraw` 会重建列表状态，请在它之后设置估计和滚动回调。

48 行拖动示例调用 `measure_all_items_for_scrollbar()`，首次布局会测量所有行。该选项适合需要精确滚动条的短列表。

## 能力

- 可见区渲染：避免长列表一次性布局所有元素。
- 动态 item 渲染：通过闭包按 index 创建原生 GPUI / Liora 节点。
- 可配置高度、overdraw 与 item 间距。
- 可选垂直拖动排序：开启后每行前端显示 Grip 拖拽把手，拖动项会沿垂直方向跟随鼠标，并通过 `on_reorder` 获取即时排序结果。
- 内置 `VirtualScrollbar`，滚动条坐标直接来自 `ListState`。
- 适合 Liora Docs 这类 Markdown block 流，也适合业务数据长列表。

## 基础用法

::Demo{component="VirtualizedListBasic"}::

### 代码

```rust src="virtualized_list/basic.rs"
```

## 垂直拖动排序

::Demo{component="VirtualizedListDraggable"}::

### 代码

```rust src="virtualized_list/draggable.rs"
```

## 设计说明

`VirtualizedList` 不是 Web 虚拟滚动。它仍然运行在 GPUI 原生窗口中：列表状态由 `ListState` 管理，滚轮事件、布局测量、可见范围和滚动条定位都发生在 Rust / GPUI 元素树内。

`set_item_count` 只表达尾部增减。按原始顺序显示等高数据时，若在开头插入 N 行，先用 `list_state().logical_scroll_top()` 读取位置，更新数据和行数，再将 `item_ix` 加 N，并保留 `offset_in_item` 调用 `scroll_to`。行高变化时调用 `remeasure_items` 或 `remeasure` 更新测量。
