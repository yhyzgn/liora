# Quick Start

本页从一个空目录开始，演示如何创建 Rust 项目、接入 GPUI、接入 Liora，并打开一个包含 Liora 组件的原生窗口。示例以 Linux/Fedora 为主，同时列出 macOS、Ubuntu/Debian 和 Windows 的准备事项。

## 0. 先理解 GPUI 的核心模型

在写代码前先记住几个 GPUI 概念：

- **Application**：`gpui_platform::application().run(...)` 启动原生事件循环。所有窗口和全局状态都在这个循环里创建。
- **App**：应用级上下文，常用于注册全局状态、初始化主题、打开窗口、创建顶层 `Entity`。
- **Window**：单个原生窗口上下文，负责焦点、输入事件、布局、绘制和窗口级 overlay。
- **Entity<View>**：持久化的、有状态 View。输入框、开关、选择器这类组件必须放在 Entity 中，才能保留焦点、输入值、选中状态和动画状态。
- **Render / RenderOnce**：`Render` 用于有状态 View，`RenderOnce` 更适合一次性元素。交互组件通常实现 `Render`。
- **IntoElement / AnyElement**：把组件组合成 GPUI 可布局、可绘制的元素树。
- **Context<Self>**：View 内部上下文，用来 `cx.new(...)` 创建子 Entity、`cx.notify()` 触发重绘、注册 listener。

Liora 在这些概念之上提供组件、主题、Portal、全局消息层和常用布局组件。

## 1. 安装 Rust

建议使用 rustup：

```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable
rustup component add rustfmt clippy
```

Windows 请在 PowerShell 中使用 rustup 官网给出的安装器，并确保 Git 与 C++ 构建工具可用。

## 2. 安装系统依赖

GPUI 是原生 GPU UI 框架，Linux 下需要字体、窗口系统、XKB/X11/Wayland、Vulkan 和 C/C++ 构建工具。Liora 仓库已提供 Fedora 脚本：

```shell src="quick_start/deps_fedora.sh"
```

Ubuntu / Debian 可按下面安装常见依赖：

```shell src="quick_start/deps_ubuntu.sh"
```

macOS 需要 Xcode、命令行工具和 CMake：

```shell src="quick_start/deps_macos.sh"
```

Windows 需要 Rust MSVC 工具链、Visual Studio Build Tools、Git 长路径和可用 GPU 驱动：

```powershell src="quick_start/deps_windows.ps1"
```

注意：Linux 运行窗口时还需要可用的 Vulkan 驱动。如果窗口无法打开或报 `NoSupportedDeviceFound`，先用 `vulkaninfo` 或 `vkcube` 检查显卡驱动。

## 3. 创建一个新的 Rust 项目

```shell src="quick_start/create_project.sh"
```

这里使用 binary crate，因为我们马上要打开一个原生窗口。对于真实产品，推荐使用 workspace：把应用放在 `apps/your-app`，共享组件放在 `crates/*`。

## 4. 配置 Cargo 依赖

将应用与当前 `liora` 源码目录并列放置。示例直接引用下文导入的组件、核心和图标 crate，通过 `gpui_platform::application()` 启动原生事件循环。已发布的 Liora 0.7.0 依赖 GPUI 0.2.2，不能与此处的 GPUI 0.3 混用。

```toml src="quick_start/app_cargo.toml"
```

只需要基础控件时，将上例的 `liora-components` 依赖替换为 `liora-components = { path = "../liora/crates/liora-components", default-features = false }`，使用 `liora_components` 导入控件。保留相同的 GPUI 版本和平台配置。通过 `features` 按需启用 `charts`、`code-editor`、`markdown`、`pdf`、`qrcode`、`remote-images`、`syntax-highlighting` 或 `terminal`。其他依赖也可能启用这些功能，可用 `cargo tree -e features -i liora-components` 核对最终配置。

几个关键点：

- `gpui` 与 `gpui_platform` 使用相同的官方 Git 修订。后续匹配的 SDK 发布包会保留 `=0.3.0` 的 registry 依赖，应用根清单的 `[patch.crates-io]` 将其统一到上述修订。使用源码且依赖树已统一时可省略 patch。
- 关闭默认特性后，在应用的通用依赖中启用 `gpui_platform/image`，为所有平台提供图片解码支持。
- Linux / FreeBSD app 需要在 target-specific dependencies 中同时为 `gpui` 与 `gpui_platform` 显式启用 `wayland`、`x11`、`font-kit`。
- macOS app 需要同时为 `gpui` 与 `gpui_platform` 启用 `font-kit`。
- Windows app 使用 GPUI Windows 后端，运行效果需在 Windows 实机验证。
- 组件库 crate 不应该开启平台 feature；平台 feature 应放在最终 app crate 的 `cfg(...)` target dependency 中。
- 需要统一的 `liora` 入口时，参照 Adoption Guide 引用同一份源码下的 `crates/liora`。

## 5. 启用自动图标资源优化

如果应用使用 Liora 内置图标库，把 `liora-icons-optimizer` 加到应用 crate 的 `[build-dependencies]`，并在已有 `build.rs` 中调用一次 builder。之后 `cargo check` / `cargo run` / `cargo build` 都会自动扫描源码、生成 `target/liora/icons/apps/<app>/assets/liora-icons`，并由打包工具自动带入安装包；开发者不需要手动复制 SVG 或运行额外命令。

```toml
[build-dependencies]
liora-icons-optimizer = { path = "../liora/crates/liora-icons-optimizer" }
```

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .bundle_auto()
        .run();

    // Keep your existing build.rs work here, such as Windows resources.
}
```

运行时只需要在应用启动时安装 asset source。缺失的虚拟图标会显示可见占位符；只有排查路径问题时才需要设置 `LIORA_ICON_DEBUG=1` 查看候选路径链路。普通应用避免使用 `IconName::all()`，否则会自动打包整个图标库。

```rust
gpui_platform::application()
    .with_assets(liora_icons::IconAssetSource)
    .run(|cx| {
        liora_components::init_liora(cx);
    });
```

## 6. 初始化 Liora 并打开窗口

最小可运行窗口包括三步：

1. 启动 `gpui_platform::application()`。
2. 调用 `liora_components::init_liora(cx)`，一次性注册 Liora core/theme 状态、组件全局服务和 key bindings；它默认使用 `ThemeMode::System` 跟随系统主题。
3. 在 `cx.open_window(...)` 回调中用 `cx.new(...)` 创建根 View。GPUI 0.3 返回窗口创建任务，直接丢弃会取消创建。需要窗口句柄时等待任务完成，示例使用 `TaskExt::detach_and_log_err` 在后台完成创建并记录错误。

```rust src="quick_start/main_window.rs"
```

## 7. 注册系统平台菜单

平台菜单和窗口内菜单栏是两个层级：`Menu::register(cx, menus)` 注册 GPUI 官方平台菜单；如果你还希望在窗口内容里稳定显示 `File / Edit` 这一行，就把同一份 descriptor 渲染成 `MenuBar` 放进 header / Shell / TitleBar。

```rust src="quick_start/platform_menu.rs"
```

## 8. 在 View 中组合 Liora 组件

GPUI 的推荐写法是：状态放在 View 字段里，渲染时把这些字段转换为元素。下面示例演示了按钮、标题、文本、输入框和开关：

```rust src="quick_start/component_view.rs"
```

注意事项：

- `Input`、`Switch`、`Select` 等有状态组件要作为 `Entity<T>` 字段保存，不要在每次 `render` 中临时创建后丢弃。
- 事件回调用 `cx.listener(...)` 或组件自己的 `on_click` / `on_change` API。
- 修改 View 自身状态后调用 `cx.notify()`，让 GPUI 安排下一帧重绘。
- 需要弹层或全局提示的应用，要在根布局末尾渲染对应 Portal / Message 层。
- 字体默认走系统；如果要像 Gallery/Docs 一样指定应用级字体，请先注册字体资源，再在 `Options::system().with_fonts(...)` 中指定有序 fallback family。详见下一节“应用级字体自定义”。

## 9. 应用级字体自定义

Liora 把字体分成两个步骤：**加载资源** 和 **选择 family / weight**。系统已安装字体不需要加载文件，直接用 `FontConfig::system().with_ui_families([...]).with_ui_weight(...).with_code_families([...])` 指定有序兜底列表和可选默认字重即可；随应用分发的私有字体要先通过 `load_app_fonts` / `load_fonts_from_dir` / `load_font_assets` / `load_embedded_fonts` 注册，再用 `init_liora_with_options(...)` 或运行时 `set_font_config(...)` 生效。

Gallery 和 Docs 当前采用同一策略：源码运行时扫描 `apps/<app>/assets/fonts`，并通过 `with_ui_weight(FontWeight::MEDIUM)` 指定默认 UI 字重；发布产物拆成 `without-fonts` 和 `with-fonts` 两种。默认 `without-fonts` 不携带应用字体文件、体积更小；`with-fonts` 安装包 / portable archive 会带上外部 `assets/fonts`，裸可执行程序则通过 `embedded-fonts` feature 内嵌一个较小的 `MiSans-Medium.ttf` fallback。这样既能保证源码运行时可直接看到 MiSans，也能让正式发布产物在体积和字体一致性之间明确选择。

两应用的代码字体列表留空，继承 SDK 的具体候选栈：Consolas、JetBrains Mono、SF Mono、Menlo、Monaco、Lilex、DejaVu Sans Mono、Liberation Mono、Noto Sans Mono、Ubuntu Mono、Courier New。UI 和代码字体在 SDK 初始化、调用 `set_font_config` 或 SDK 成功注册字体时一并解析并缓存。直接使用 GPUI `add_fonts` 后，请重新调用 `set_font_config` 刷新缓存。显式代码列表仍按原顺序选首个可用 family，均不可用时保留最后候选；也允许宿主明确选择比例字体。

这些 family 名不供应字体文件；没有任何候选时最后请求 DejaVu Sans Mono，平台仍可能替代为比例字体。需要确定等宽效果时请安装或注册具体字体；不能把 `Monospace` 或 `.ZedMono` 当作自动可用的等宽字体，CJK/emoji 覆盖也不作通用保证。

```rust src="quick_start/fonts.rs"
```

注意事项：

- 支持的输入扩展名包括 `ttf`、`otf`、`ttc`、`otc`、`woff`、`woff2`，但实际解析能力取决于官方 GPUI 在当前平台的字体后端。
- 原生桌面发布优先使用 `ttf` / `otf` / `ttc` / `otc`；如果使用 `woff` / `woff2`，务必配合 `FontLoadOptions::require_family(...)` 检查目标 family 是否真的可见。
- 外部目录先完整发现、再注册该根目录下的文件；不可读子目录会让该根目录跳过注册并记入 `failures`，不会冒充目录不存在。发现成功后，单个文件读取或注册失败不会阻止后续文件。
- `ExternalThenEmbedded` 会在必需 family 仍不可用时尝试嵌入字体，即使外部源已增加 `loaded`。请同时检查 `failures` 与 `missing_required_families`；`loaded` 只表示源被后端接受，不保证解析成功或字形可见。
- 必需 family 检查在每个加载阶段共用一份可用字体族快照，必需列表为空时不枚举；跳过嵌入 fallback 时复用外部阶段结果，尝试 fallback 后重新检查。缺失项的顺序、重复项和精确名称匹配不变。
- `with_ui_families([...])` 和 `with_code_families([...])` 都是有序 fallback 列表，不是单个 family；它们不会自动选择 Medium/Bold face。要指定默认字重，请用 `with_ui_weight(FontWeight::MEDIUM)` / `with_code_weight(...)`。建议把品牌字体放前面，把跨平台系统字体放后面。
- 字体资源属于应用级资产。SDK 只提供加载和配置 API，不会强制把某套字体耦合进所有下游应用。

## 10. 运行和验证

```shell src="quick_start/verify.sh"
```

在 Liora 仓库内还可以直接运行官方应用：

```shell src="quick_start/run.sh"
```

## 常见问题

- **Linux 编译找不到 `fontconfig.pc` 或 `freetype2.pc`**：安装 `fontconfig-devel` / `freetype-devel` 或 Ubuntu 对应的 `libfontconfig-dev` / `libfreetype-dev`。
- **找不到 `c++`**：安装 `gcc-c++`、`g++` 或完整 build essentials。
- **窗口打不开 / GPU 报错**：优先检查 Vulkan 驱动和桌面会话。Linux 需要 Vulkan 1.3 级别的驱动能力；Windows 需要最新显卡驱动。
- **组件状态每次刷新都丢失**：不要在 `render` 中临时 `cx.new`；把 Entity 存在 View struct 字段里。
- **弹层位置不对**：弹层类组件通常要捕获 trigger bounds，并通过 Liora Portal 在窗口 overlay 层渲染。
