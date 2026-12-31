# StatusBar

`StatusBar` 是桌面应用底部状态条组件。它提供 `left / center / right` 三段区域，适合展示连接状态、后台任务、当前文件/页面、版本、快捷键、更新状态等轻量信息。

## 应用壳状态

主文案和详情默认均为 12 px，详情用较弱的文字颜色区分。用 `StatusBarItem::text_size(11.5)` 可以同时调整该项的主文案、分隔点和详情。自定义元素保留自己的字号。

将状态栏放在窗口底部时，使用 `Shell::status_bar(bar)`。默认高度为 32 px，可用 `StatusBar::height(28.0)` 调整，最小为 24 px。使用 `borderless()` 可隐藏顶部分隔线。

### 效果

::Demo{component="StatusBarShell"}::

### 代码

```rust src="status_bar/shell.rs"
```

## 语义状态

### 效果

::Demo{component="StatusBarTones"}::

### 代码

```rust src="status_bar/tones.rs"
```

## 自定义区域

### 效果

::Demo{component="StatusBarCustom"}::

### 代码

```rust src="status_bar/custom.rs"
```


## 高级交互布局

### 效果

::Demo{component="StatusBarAdvanced"}::

### 代码

```rust src="status_bar/advanced.rs"
```
