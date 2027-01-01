# Empty

`Empty` 用于在列表、表格或搜索结果没有数据时给出明确占位提示，并可追加引导操作。

## 基础用法

默认空状态使用 56 px 图标和“暂无数据”文案。说明文字按父容器宽度居中换行。列表有结果时，在宿主的条件分支中直接构建列表，避免同时创建空状态的插图和操作。

### 效果

::Demo{component="EmptyBasic"}::

### 代码

```rust src="empty/basic.rs"
```

## 自定义描述

使用 `description` 覆盖默认文案，让空状态更贴近当前业务场景。

### 效果

::Demo{component="EmptyDescription"}::

### 代码

```rust src="empty/description.rs"
```

## 自定义图片

使用 `image` 注入任意原生节点，例如搜索、归档或网络状态图标。自定义插图保留 160 px 高度，宽度受容器限制。固定尺寸的自定义内容需要自行适配可用宽度。

### 效果

::Demo{component="EmptyImage"}::

### 代码

```rust src="empty/image.rs"
```

## 底部操作

使用 `extra` 在空状态底部追加按钮，引导用户创建第一条数据或调整筛选条件。

### 效果

::Demo{component="EmptyExtra"}::

### 代码

```rust src="empty/extra.rs"
```
