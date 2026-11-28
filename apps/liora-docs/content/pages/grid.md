# Grid

`Grid` 是 Liora 的二维布局控件，适合图标墙、卡片墙、设置入口、仪表盘摘要等场景。它不是数据表格；结构化数据请使用 `Table` 或 `VirtualizedTable`。

## 两种横向自适应

### 效果

::Demo{component="Grid"}::

### 代码

```rust src="gallery/grid_demo.rs"
```

## API 边界

- `Grid::fit_item(size)` / `fit_item_sm()` / `fit_item_md()` / `fit_item_lg()`：item 尺寸固定，容器宽度变化时自动改变列数。
- `Grid::fit_columns(n)`：列数固定，item 随容器宽度缩放。
- `GridItem` 默认正方形并居中内容，适合图标墙；调用 `rectangular()` 可变成内容高度自适应卡片。
- `GridItem::on_click(...)` 会自动启用 pointer + hover 反馈、Tab 焦点和按钮语义；匹配的鼠标按下/释放或焦点上的 Enter/Space 释放触发一次回调，不会因布局或从外部拖入释放而触发。
- 为可点击项设置稳定的 `id(...)` 和说明动作的 `aria_label(...)`；仅使用 `hover_group(...)` 的展示项不会进入 Tab 顺序。
- `GridItem::hover_group(group)` 可把卡片 hover 状态同步给内部 `Icon::group_hover_primary(group)` / `Text::group_hover_primary(group)`，适合图标墙 hover 时图标与名称一起变成主题 primary 色。
