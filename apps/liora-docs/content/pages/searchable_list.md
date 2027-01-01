# SearchableList

`SearchableList` 是可复用的过滤列表底座，适合被 `Select::searchable`、命令面板、设置项搜索和资源选择器复用。它统一处理 value/label/description/group/disabled/selected/empty state，避免每个复合控件重复实现过滤和分组渲染。

匹配行超过 `max_height`（默认 260px）时，列表在限定高度内纵向滚动；`max_items` 仍限制匹配结果总数，而不是滚动视口内的行数。

独立列表是一个 Tab 停靠点；↑ / ↓、Home / End 跳过禁用项并显示活动行，Enter 调用一次 `on_select`。`SearchableListPanel` 保持输入焦点并保存选中项，空格可正常输入搜索词，Tab / Shift+Tab 离开输入框。列表下方的 Selected 展示应用回调保存的值。查询变化会清空活动行并回到列表顶部，已选值保持不变。无结果时 Enter 不提交。过滤按输入顺序保留前 `max_items` 条匹配行，分组标题不计入上限。

## 基础分组列表

### 效果

::Demo{component="SearchableListBasic"}::

### 代码

```rust src="searchable_list/basic.rs"
```

## 查询过滤

### 效果

::Demo{component="SearchableListFiltered"}::

### 代码

```rust src="searchable_list/filtered.rs"
```

## 空态与数量限制

### 效果

::Demo{component="SearchableListEmpty"}::

### 代码

```rust src="searchable_list/empty.rs"
```
