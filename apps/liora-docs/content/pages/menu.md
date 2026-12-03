# Menu / MenuBar

`Menu` / `MenuItem` / `MenuBar` 是基于 GPUI 官方 `Menu` / `MenuItem` / `App::set_menus` 的应用菜单描述、注册桥接和窗口内预览组件。它适合三类场景：接入 macOS/Windows/Linux 平台菜单、自定义窗口内菜单、以及把应用命令结构桥接到 Command Palette。

> 关键区别：`Menu::register(cx, menus)` 注册的是 GPUI 官方平台菜单，它不属于窗口内元素树；`MenuBar` 是 Liora 提供的窗口内可见 fallback/preview。是否需要两者同时使用，取决于平台和 frame 模式。

## 能力

- 顶层菜单标题和命令项。
- 快捷键展示。
- 分隔线。
- 禁用项。
- 嵌套 submenu 描述。
- 普通 item 自动使用 pointer cursor，并可通过 `on_select` 分发 action。
- 内置常用 action：NewWindow、Open、OpenFile、OpenFiles、OpenFolder、OpenFolders、Save、SaveAs、Close、Quit、CommandPalette、ToggleSidebar、ToggleStatusBar、ZoomIn、ZoomOut、ZoomReset、OpenUrl、CopyText、Custom。
- 可直接渲染为 Liora 原生预览，便于 Gallery/Docs/设置页展示同一份 descriptor。

## 平台菜单与窗口内 MenuBar 的区别

- **需要接入操作系统菜单语义**：使用 `Menu::register(cx, menus)`。它会直接委托 GPUI 官方 `App::set_menus`；macOS 通常显示在屏幕顶部全局菜单栏，Linux/Windows 是否显示由 GPUI 平台后端和桌面环境决定。
- **需要每个平台、每种 frame 下都在窗口内可见**：使用 `MenuBar::new(menus)`。`MenuBar` 是 Liora 的普通窗口内组件，可放在 `Container` header、`Shell` top slot 或自定义 `TitleBar`。
- **System frame 且接受平台决定菜单位置**：只调用 `Menu::register(...)`。这适合 macOS 原生体验；在某些 Linux/Wayland/KDE/GNOME/Windows 环境下窗口内可能看不到菜单。
- **System frame 但必须在窗口里看到菜单**：同时调用 `Menu::register(...)`，并在 header 中放 `MenuBar`。Gallery 采用这个模式：平台菜单保持注册，同时窗口 header 提供可见 fallback。
- **Custom frame / client-side decorations**：调用 `Menu::register(...)`，并在自定义 chrome/header 中放 `MenuBar`。自定义标题栏替换系统 chrome 后，平台不会自动把菜单插入你的 GPUI 元素树。
- **只做文档、设置页、命令结构预览**：只渲染 `MenuBar` 或单个 `Menu`，并关闭 `.perform_builtin_actions(false)`，避免示例点击触发退出、打开浏览器等真实副作用。

因此，`Menu::register(...)` 和 `MenuBar` 不是重复功能：前者交给平台，后者保证应用 UI 内稳定可见。真实应用通常维护同一份 `Menu` descriptor，然后分别用于平台注册、窗口内 fallback、命令面板和快捷键说明。

```rust
use gpui::App;
use liora_components::{Menu, MenuBar, MenuItem};

fn app_menus() -> [Menu; 2] {
    [
        Menu::new("File")
            .item(MenuItem::open_file())
            .item(MenuItem::open_folder())
            .item(MenuItem::separator())
            .item(MenuItem::quit()),
        Menu::new("Edit")
            .item(MenuItem::undo())
            .item(MenuItem::redo())
            .item(MenuItem::separator())
            .item(MenuItem::copy())
            .item(MenuItem::paste()),
    ]
}

fn register_platform_menu(cx: &mut App) {
    // GPUI official platform menu path: App::set_menus.
    Menu::register(cx, app_menus());
}

fn visible_fallback_menu_bar() -> MenuBar {
    // Window-internal fallback/preview. Put this in Container header, Shell, or TitleBar.
    MenuBar::new(app_menus()).perform_builtin_actions(false)
}
```

## GPUI 平台菜单注册

这一节是系统级 / 平台级菜单的正确集成方式。它调用 `Menu::register(cx, menus)`，实际委托给 GPUI 官方 `App::set_menus`。平台菜单不属于 Docs 内容区的 GPUI 元素树；运行 Gallery/Docs 应用时，菜单会按操作系统和窗口 frame 策略显示在平台菜单位置。

### 效果

::Demo{component="MenuPlatformRegistration"}::

### 代码

```rust src="menu/gpui_register.rs"
```

## Descriptor Preview

`Menu` descriptor 可以独立预览，用于文档、设置页、命令结构说明或调试。这不是系统级菜单栏，只是把同一份菜单数据渲染成窗口内说明面板。

同一窗口中有多个标题相同的独立 inline `Menu` 时，请为每个实例设置不同且稳定的 `.id("...")`，以隔离预览内容和键盘焦点状态。

### 效果

::Demo{component="MenuDescriptor"}::

### 代码

```rust src="menu/descriptor.rs"
```

## Window Fallback MenuBar

`MenuBar` 是窗口内 fallback / preview：适合自定义 `TitleBar`、`Shell` 顶部区域、Linux/Windows 下需要稳定可见的应用菜单入口，或设置页中的菜单预览。它不是 GPUI 平台菜单本体；真正的系统级平台菜单仍然应通过上面的 `Menu::register(cx, menus)` 注册。

选择可用的叶子命令会关闭该 `MenuBar` 入口自己的弹层，再调用 `on_select`；回调可重新打开相同 ID 的弹层。禁用项与子菜单父项不会因此关闭菜单，单独渲染的 `Menu` 预览与其他弹层不受影响。顶部入口是可通过 Tab 聚焦的 `Button`，Enter/Space 用于开关菜单。Escape 与焦点恢复沿用共享 `Popover` 行为。
打开弹层后，焦点落在第一个可用命令行；Up/Down/Home/End 在含嵌套子菜单的已渲染行间移动，并跳过禁用项与分隔线。Enter/Space 对当前行只触发一次。Escape 关闭弹层并将焦点还给触发按钮；Tab/Shift+Tab 关闭弹层并继续宿主窗口的正向/反向焦点遍历。窗口内独立 `Menu` 预览保留普通 Tab 进入和离开命令行的行为。

Gallery 与 Docs 的窗口内菜单预览都显示最近一次激活的可见命令标签及累计激活次数。普通预览只更新各自的本地演示状态，不执行 Quit、打开 URL 或复制文本；Gallery 中明确标注的 System dialogs 示例仍保留实际系统路径对话框及其选择回调。

### 效果

::Demo{component="MenuBar"}::

### 代码

```rust src="menu/bar.rs"
```

## Window Layout Usage

`MenuBar` 可以作为普通 Liora 控件放进 `TitleBar`、`Shell` 顶部栏或任何窗口内布局中。它只负责窗口内 fallback / preview；系统平台级菜单仍然通过 `Menu::register(cx, menus)` 注册。

### 效果

::Demo{component="MenuBarWindowUsage"}::

### 代码

```rust src="menu/window_usage.rs"
```

`Menu::register(cx, menus)` 只注册 GPUI 官方平台菜单；窗口内容里的 `File / Edit / View / Help` 这一行来自上面代码中的 `MenuBar::new(...)`。

## Action Catalog

`MenuAction::catalog()` 可用于在帮助页、设置页或文档中展示全部内置 action。

### 效果

::Demo{component="MenuActions"}::

### 代码

```rust src="menu/actions.rs"
```

## 集成建议

`Menu` 是 Liora 对 GPUI 官方应用菜单模型的描述层。真实平台菜单应通过 `Menu::register(cx, menus)` 或 `Menu::register_with_action_mapper(cx, menus, mapper)` 委托给官方 `App::set_menus`；窗口内可见 fallback/preview 则使用 `MenuBar`。应用可以把同一份 descriptor：

1. 通过 GPUI 官方 `App::set_menus` 注册系统菜单；
2. 渲染到自定义 `TitleBar` 的菜单入口；
3. 转换为命令面板数据源；
4. 在设置页或关于页中展示当前快捷键。

其中 `Open` / `OpenFile` / `OpenFiles` / `OpenFolder` / `OpenFolders` 会通过 GPUI 官方 `prompt_for_paths` 打开系统文件/目录选择窗口，`Save` / `SaveAs` 会通过 `prompt_for_new_path` 打开系统保存路径窗口，并用 `on_paths_selected` 回传 `Option<Vec<PathBuf>>`。`Close`、`Quit`、`OpenUrl`、`CopyText`、`ZoomIn`、`ZoomOut`、`ZoomReset` 也是 Liora 可以直接执行的通用平台效果；NewWindow、CommandPalette、ToggleSidebar、ToggleStatusBar、Custom 只表达标准命令语义，应用应在 `on_select` 中根据自己的窗口、文件、布局、缩放或命令面板状态完成处理。Gallery/Docs 预览面板通常使用 `.perform_builtin_actions(false)`，避免点击示例时真正退出程序、打开浏览器或写入剪贴板；真实应用菜单可保持默认开启。

Gallery 与 Docs 的系统菜单将 File → Quit、Edit → Cut/Copy/Paste/Select All、View → Zoom In / Zoom Out / Reset Zoom、Help → GitHub / About 接到应用 handler；Gallery 的可见 header fallback 也执行这些命令。Docs 的窗口内 fallback 只显示在 Linux/FreeBSD header，提供同一组菜单命令。Open、OpenFile、OpenFolder、Save、SaveAs 与其他尚未实现的 app-owned shell 命令仍未接线。GitHub 项仅把 `https://github.com/yhyzgn/liora` 交给 GPUI 平台 URL opener。三项 Zoom 仅修改当前窗口的 `rem_size`（每次增减 1 px、最小 8 px、重置为 16 px），共享执行分支会请求该窗口的下一帧；它们不会改变其他窗口或承诺全局字体/固定 px 控件等比例缩放。locale 重注册只刷新系统菜单 handlers 不重复安装。Docs 页面内 Menu/MenuBar 仍是无副作用预览；系统菜单可见性依赖宿主平台，URL handoff 不代表浏览器页面加载成功。

Linux/FreeBSD 的 GPUI backend 仅保存系统菜单，没有激活入口，因此 Docs header 提供本地化 MenuBar fallback；它不仅包含 **Help → GitHub**，也沿用 Docs 的 Quit、Edit、Zoom 和 About dispatch。macOS/Windows 不增加该 fallback。此入口不属于 Markdown 内容预览。
