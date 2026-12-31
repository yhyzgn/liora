# Shell

`Shell` 是 Liora 的高层应用框架控件，统一封装应用窗口常见区域：可选自定义 `TitleBar`、header、left sidebar、right sidebar / inspector、可滚动 main、footer 和 overlay。它适合大多数产品型桌面应用；只有在需要更底层控制时，才直接组合 `AppWindowFrame`、`Container`、`TitleBar` 和 `Sidebar`。

本页同步 Gallery 当前的 Shell 用例：每一个效果后面都紧跟对应代码，避免先堆效果再集中展示代码。

Shell 在内容根节点应用 `FontConfig` 的 UI 字体和字重，页眉、侧栏、正文、页脚和浮层中的控件都可继承。未设置的字段沿用父级样式。

## 完整产品框架

### 效果

::Demo{component="ShellFullProduct"}::

### 代码

```rust src="shell/full_product.rs"
```

## System frame 内容优先工作区

用 `Shell::status_bar` 直接挂载状态栏。高度、背景和顶部分隔线由 `StatusBar` 控制，省去外层页脚的留白和第二条边框。通用页脚仍使用 `Shell::footer`。两个方法共用一个位置，以最后调用的为准。

### 效果

::Demo{component="ShellContentFirst"}::

### 代码

```rust src="shell/content_first.rs"
```

## 嵌入式 Shell

### 效果

::Demo{component="ShellMinimal"}::

### 代码

```rust src="shell/minimal.rs"
```

## 使用建议

- `Menu`、`Input` 等有状态组件应保存在父 View 的 `Entity<T>` 字段中，不要在每次 `render` 临时创建。
- `Shell` 负责区域结构；业务路由、搜索过滤、菜单 active 状态仍放在应用层。
- `titlebar(...)` 只在 custom frame 场景渲染；应用首次打开窗口时仍应通过 `apply_window_frame_mode(..., WindowFrameMode::Custom)` 同步 GPUI decoration 行为。
- 运行时切换 frame mode 时要遵循 Zed/GPUI 的平台边界：Linux/FreeBSD 可以 live request decorations；Windows/macOS 的 `appears_transparent` 是窗口创建参数，需要重开窗口后生效。
- Gallery / Docs 示例不要直接使用 GPUI 原生元素布局来绕过 SDK；如果缺少布局能力，应补充 Liora 组件封装。
