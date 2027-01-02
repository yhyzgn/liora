# Tag

`Tag` 用于标记、分类和轻量选择。Docs 按单个效果拆分展示，代码紧贴对应效果。

每个 `Tag` 默认拥有独立 ID，与显示文字和语言无关。每次渲染时重新构造且需要保留键盘焦点的标签应使用 `.id(...)`，动态列表使用稳定的业务 ID，而不是可能变化的显示位置。`closable(true)` 的关闭按钮可通过 Tab 聚焦、Enter 或 Space 激活；`on_close` 通知调用方，移除状态由调用方管理。

关闭按钮的小号、默认和大号点击区域分别为 18、22 和 24 px。将指针拖出再松开会取消删除。

键盘连续移除时，由宿主决定焦点去向。Gallery 在确认要删除当前标签后，先通过 `window.last_input_was_keyboard()` 判断输入方式，再调用 `window.focus_next(cx)`，最后移除标签。下一项接续焦点，最后一个标签移除后焦点落到新增按钮。

## 基础类型

### 效果

::Demo{component="TagTypes"}::

### 代码

```rust src="tag/types.rs"
```

## 可移除标签

### 效果

::Demo{component="TagClosable"}::

### 代码

```rust src="tag/closable.rs"
```

## 不同主题

### 效果

::Demo{component="TagThemes"}::

### 代码

```rust src="tag/themes.rs"
```

## 不同尺寸

### 效果

::Demo{component="TagSizes"}::

### 代码

```rust src="tag/sizes.rs"
```

## 圆角标签

### 效果

::Demo{component="TagRound"}::

### 代码

```rust src="tag/round.rs"
```

## 流式布局与折叠

### 效果

::Demo{component="TagFlow"}::

### 代码

`TagFlow` 仍复用原 `Tag`，只负责 wrap、gap、align 与轻量折叠策略。`max_rows` 会根据 `estimated_items_per_row` 计算展示数量，并自动追加 overflow indicator。

```rust src="tag/flow.rs"
```
