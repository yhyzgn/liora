# Tray

`liora-tray` 是 Liora 的系统托盘封装层。它把 `tray-icon` 与 `muda` 收敛为 Liora 自己的 `TrayConfig`、`TrayMenuItemSpec` 和 `TrayCommand`，让 GPUI 主程序只处理窗口生命周期与业务命令。

原始像素 API `icon_from_rgba` 对可表示的长度不匹配保留准确的 `InvalidRgba` 字节数；所需 RGBA 字节数超出 `usize` 时，返回 `TrayError::BadIcon`（内部为错误种类 `InvalidInput` 的 `BadIcon::OsError`），而不是算术溢出。原生后端限制仍然适用。

> 应用可用 `cx.set_quit_mode(gpui::QuitMode::Explicit)` 在最后一个窗口关闭后保持驻留，并在用户主动退出时调用 `cx.quit()`。托盘可见性和关闭窗口时的行为由宿主决定。

## 主窗口控制用例

`cargo run -p liora-gallery` 与 `cargo run -p liora-docs` 会在应用启动时分别创建独立的系统托盘图标。Gallery 和 Docs 的 PNG/SVG 托盘状态图标分别位于 `apps/liora-gallery/assets/tray-icons/` 与 `apps/liora-docs/assets/tray-icons/`，由应用层通过 `icon_from_png_bytes(...)` 加载；托盘菜单也由各自应用本地定义。`liora-tray` 只提供通用托盘 API，不内嵌任何应用专用资源、默认菜单或业务行为。

本页和 Gallery 内部的 Tray 页面额外在主窗口中提供可视化控制台：状态来自全局 `TrayControlCenter`，按钮会分发真实 `TrayCommand`，用于切换动态图标、显示/隐藏主窗口、开启/关闭状态栏驻留、显示/隐藏托盘图标，以及控制托盘图标左键单击/双击后是否自动显示主窗口。该开关仅在当前运行中生效，不改变启动时窗口创建，也不保存到下次运行。这样 Docs 看到的并不是普通按钮列表，而是与 Gallery 同步的真实 tray 状态预览。

### 效果

::Demo{component="Tray"}::

### 代码

```rust src="tray/basic.rs"
```

## 状态栏驻留开关

应用可以在页面/设置中暴露「是否开启状态栏驻留」，不要只藏在托盘菜单里。开启时保留 `Tray` 并在关闭窗口时隐藏到托盘；关闭时隐藏托盘并在用户选择退出时调用 `cx.quit()`，避免留下不可见进程。

### 效果

::Demo{component="TrayResidency"}::

### 代码

```rust src="tray/residency.rs"
```

## 基础安装

最小配置包含托盘 id、tooltip、图标和菜单。菜单是应用策略：SDK 不提供 `default_*_tray_menu` 之类的默认业务菜单。`Tray` 需要被保存到应用状态中，确保生命周期覆盖整个进程。

### 效果

::Demo{component="TrayInstall"}::

### 代码

```rust src="tray/basic.rs"
```

## 动态修改图标

托盘图标可在运行时切换，适合同步中、异常、离线、未读消息等状态。菜单项可以映射为 `TrayCommand::SetIcon(name)`，主程序收到命令后调用 `set_icon` 或 `set_icon_from_path`。

### 效果

::Demo{component="TrayDynamicIcon"}::

### 代码

```rust src="tray/dynamic_icon.rs"
```

## CheckBox 菜单

`CheckMenuItem` 用于表达开关型的运行时状态，例如「托盘图标点击时自动显示主窗口」「静音通知」。配置中保留稳定 command id 后，可用 `set_check_state` 与 `is_checked` 同步菜单状态；菜单项本身不负责持久化，是否跨重启保存由宿主应用另行实现。

### 效果

::Demo{component="TrayCheckbox"}::

### 代码

```rust src="tray/checkbox.rs"
```

## 关闭窗口确认

启用状态栏驻留后，用户点击窗口关闭按钮时不应直接退出。推荐弹出确认：

- **关闭进程**：真正退出应用。
- **隐藏到托盘**：关闭主窗口，进程继续驻留在 tray；之后可从托盘菜单或主窗口控制入口重新创建并显示窗口。
- **记住本次选择**：保存为 `TrayCloseAction`，下次关闭窗口时直接执行该策略；也可以在主窗口页面恢复为「每次询问」。

Gallery 与 Docs 在没有剩余窗口时关闭状态栏驻留会立即退出进程；仍有窗口时会保留当前窗口。关闭驻留后，即使之前记住了「隐藏到托盘」，关闭最后一个窗口也会退出进程，不会重新显示托盘图标。

### 效果

::Demo{component="TrayCloseConfirm"}::

### 代码

```rust src="tray/close_confirm.rs"
```

## 二级 / 三级 / N 级菜单

`TrayMenuItemSpec::submenu` 是递归结构，可以描述二级、三级甚至更深的原生菜单。建议业务命令仍保持扁平化，使用稳定 command id 做事件路由。

### 效果

::Demo{component="TrayNestedMenu"}::

### 代码

```rust src="tray/nested_menu.rs"
```

## 平台注意事项

- Linux 需要 GTK/AppIndicator 相关系统库，并且托盘与事件循环在同一线程创建。
- macOS 要在主线程创建托盘；模板图标可用 `icon_is_template(true)` 适配深浅色菜单栏。
- Windows/Linux/macOS 的托盘对象都必须常驻保存，不要在局部函数结束时丢弃。
