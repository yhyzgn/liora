# Theme System

Liora 的主题系统提供 `System`、`Light`、`Dark` 三种模式。默认推荐使用 `System`，它会通过 GPUI 的 `WindowAppearance` 跟随操作系统外观；需要固定外观时再显式切换到 `Light` 或 `Dark`。

## 三种模式

- `System`：跟随 GPUI 的窗口外观变化。Linux 启动时的默认颜色可能先于桌面偏好到达。
- `Light`：固定浅色主题，不再跟随后续系统外观变化。
- `Dark`：固定深色主题，不再跟随后续系统外观变化。

## 原生实时预览

下方复用 Gallery 的 Theme 示例。使用应用顶部的 System / Light / Dark 控件切换模式，观察 Theme mode、主题名称、语义色和控件表面同步更新。System 表示跟随当前宿主外观；仅切换到 System 不代表已验证操作系统外观变化事件。

### 效果

::Demo{component="Theme"}::

### 代码

```rust src="theme/system_mode.rs"
```

## Token 使用原则

组件内部不要写死白底、黑遮罩、浅灰边框或固定 hover 色。优先从 `Config` 读取当前主题，并使用语义 token：

- 表面：`theme.neutral.body`、`theme.neutral.card`、`theme.neutral.popover`、`theme.neutral.modal`
- 文本：`theme.neutral.text_1`、`theme.neutral.text_2`、`theme.neutral.text_3`、`theme.neutral.text_disabled`
- 交互：`theme.neutral.hover`、`theme.neutral.pressed`、`theme.primary.light_9`
- 遮罩：`theme.neutral.overlay`、`theme.neutral.mask`
- 彩色面上的文本：已知不透明实色使用 `liora_theme::filled_foreground(actual_fill)` 选择黑或白；显式前景保持不变，透明色须先解析实际合成背景，渐变使用独立策略，不能一律使用 `theme.neutral.inverted`。

默认浅色主题的 primary 和 success 实色在普通、悬停和按下时均保留白色文字或图标，对比度至少为 4.8∶1。自定义色仍根据实际背景选择前景。

### 默认中性文本对比度

默认 Light / Dark 的 `text_1`、`text_2`、`text_3` 和 `placeholder`，在 body / card / modal / popover 表面及其 neutral hover / pressed 状态上，按透明度合成后的普通文本对比度至少为 4.5:1。占位符仍是需要可读的文本，不沿用豁免于该阈值的 disabled 颜色。自定义主题、额外叠层、彩色表面与完整无障碍符合性需要单独验证。

上方 Theme live 示例展示三级文本；色块标签放在中性表面而不是颜色内部。实际输入占位符可在 Input 的原生示例中查看。


## 暗色模式下的 subtle token

`primary.light_9` / `light_8` / `light_7` 在浅色模式下是偏白的色彩 tint；在暗色模式下则是低透明度的语义色 overlay。这样 Table hover、Picker selected chip、Upload drag hover 等区域不会在深色背景上变成刺眼的浅色块。

## 应用层接入

Gallery 和 Docs 都使用同一套接入方式：

1. `liora::init_liora(cx)` 初始化默认跟随系统，并统一注册组件全局服务和 key bindings。
2. 如果产品需要固定启动主题，调用 `liora::init_liora_with_mode(cx, ThemeMode::Light | ThemeMode::Dark | ThemeMode::System)`。
3. 最大化启动窗口使用 `startup_maximized_window_bounds(cx, fallback)`：它保留 GPUI 的 `WindowBounds::Maximized` 语义，并把当前显示器可用区域作为 restore/fallback bounds。
4. 工作区将 `gpui` 与 `gpui_platform` 固定到独立官方仓库 `zed-industries/gpui` 的同一 Git 修订，版本要求为 `=0.3.0`。
5. 使用 SDK 发布包时，应用根清单需要按 Quick Start 配置 `[patch.crates-io]`，使 registry 中的 `gpui` 依赖也使用同一官方修订。平台 feature 由最终应用启用。
6. 官方 Wayland 后端把全屏输出选择交给合成器，应用指定的显示器不能保证生效。
7. 窗口选项保留 `show: false` 并在 `open_window` 任务完成并返回窗口句柄后调用 `window.activate_window()`，与 Zed 主窗口显示时机保持一致；但 Linux 尺寸首帧正确性最终取决于应用选择的 GPUI backend 是否在平台窗口创建阶段处理初始 `Maximized` / `Fullscreen` 状态。
8. 在 `open_window` 回调一开始、创建 root view 之前调用 `attach_system_theme_observer(window, cx)`；它会先同步一次，再保活 `observe_window_appearance` 以跟随后续系统变化。
9. Linux / FreeBSD 的官方 GPUI API 没有单独的外观就绪标志。创建窗口前，应用外观为 Light 时会参考同步桌面提示。挂接观察器或重新选择 System 时直接读取窗口快照，即使桌面 portal 还未返回初值。Linux 上已观察到过期的 GTK 提示覆盖浅色初值、窗口提前切回浅色及首次读取与订阅之间漏掉变化的情况。要求确定首帧颜色时请使用固定模式。
10. 用户切换分段控件时调用 `apply_theme_mode(window, cx, mode)`，通过 GPUI 原生 `App::refresh_windows()` 为所有已打开窗口安排重绘。
11. 仅当系统主题实际改变时才需要刷新窗口。固定的 Light 或 Dark 不受操作系统主题变更影响。

## z-index helper scale

`Config.z_index_base` 是公开 `liora_core::z_index_popup`、`z_index_modal`、`z_index_notification` 与 `z_index_tooltip` helper 的数值基值，默认值为 `1000`，偏移分别为 `+100`、`+200`、`+300` 和 `+400`。宿主初始化 Liora 后可设置此值，例如：

```rust
cx.global_mut::<liora_core::Config>().z_index_base = 10_000;
```

读取 helper 时会将共享有效基值限制在 `u32::MAX - 400`，保证所有偏移都可表示且类别顺序不变；配置字段本身不会被修改。此数值刻度只供这些公开 helper 使用，不会设置现有内置 overlay 的层级。

GTK settings 的 `gtk-theme-name` 与 `gtk-application-prefer-dark-theme` 不依赖配置行顺序：`true` 优先请求深色变体；`false` 表示不额外请求深色，而不是强制浅色，因此仍保留主题名指定的深色外观。未取得可识别主题名时，显式 `false` 保留浅色启动回退。有关桌面偏好的含义，可参见 [GTK 属性定义](https://docs.gtk.org/gtk3/property.Settings.gtk-application-prefer-dark-theme.html)。

这套能力仍然是纯 Rust + GPUI 原生应用能力，不依赖 Tauri、WebView、HTML、CSS 或 DOM runtime。

## 外置字体与失败回退

上方共享示例的 **External fonts and fallback** 输入框接受宿主选择的本地字体目录。点击 **Load external font directory** 后显示 `FontLoadReport` 的 loaded、missing_dirs、failures、missing_families，以及当前解析的 UI / code family；加载不会改变宿主的 fallback 配置。输入不存在的目录再加载，检查 missing_dirs 和中英 / emoji / 等宽示例仍可显示；输入普通文件路径则检查 failures 与具体错误。家庭已由宿主加载时，missing_families 为 0 不代表本次外置目录有效，须结合其他计数判断。

示例初始目录是源码树字体目录；安装后的应用应使用自己拥有的字体目录。字体注册属于进程级操作，隐藏示例不会卸载字体。该预览不替代各平台 font backend、字形完整性或性能验证。

```rust src="quick_start/fonts.rs"
```
