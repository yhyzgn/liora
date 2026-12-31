<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/liora-logo.svg">
    <img src="assets/liora-logo.svg" alt="Liora — 纯 Rust + GPUI 原生 UI 组件库" width="220">
  </picture>

  <p><strong>面向 Rust 桌面应用的企业级 GPUI 原生组件库。</strong></p>
  <p>纯 Rust。默认使用 GPUI 原生控件。API 体系参考 Element Plus。无 Tauri 或浏览器应用壳；WRY 仅在独立 crate 中显式接入。</p>

  <p>
    <a href="README.md">English</a>
    ·
    <a href="CONTRIBUTING.md">Contributing</a>
    ·
    <a href="CHANGELOG.md">Changelog</a>
  </p>

  <p>
    <a href="https://crates.io/crates/liora"><img alt="crates.io liora" src="https://img.shields.io/crates/v/liora.svg?label=liora"></a>
    <img alt="MSRV 1.95" src="https://img.shields.io/badge/rustc-1.95%2B-dea584?logo=rust&logoColor=white">
    <img alt="Rust 2024" src="https://img.shields.io/badge/edition-2024-dea584?logo=rust&logoColor=white">
    <img alt="GPUI native" src="https://img.shields.io/badge/GPUI-official%200.3.0-7c3aed">
    <img alt="Pure Rust" src="https://img.shields.io/badge/runtime-pure%20Rust%20native-10b981">
    <img alt="Native packaging" src="https://img.shields.io/badge/packaging-native-0ea5e9">
    <a href="LICENSE.md"><img alt="Apache-2.0" src="https://img.shields.io/badge/license-Apache--2.0-blue"></a>
  </p>
</div>

---

## 目录

- [Liora 是什么？](#liora-是什么)
- [你可以用 Liora 构建什么？](#你可以用-liora-构建什么)
- [工作台 SDK](#工作台-sdk)
- [环境要求](#环境要求)
- [如何选择依赖方式](#如何选择依赖方式)
- [GPUI 依赖与本地 patch 策略](#gpui-依赖与本地-patch-策略)
- [快速开始：创建一个 Liora 应用](#快速开始创建一个-liora-应用)
- [应用初始化](#应用初始化)
- [窗口启动、系统主题与图标](#窗口启动系统主题与图标)
- [liora 下各个模块怎么用](#liora-下各个模块怎么用)
- [组件代码示例](#组件代码示例)
- [高级用法](#高级用法)
- [国际化与 Locales](#国际化与-locales)
- [组件清单](#组件清单)
- [原生打包](#原生打包)
- [常见问题与排查](#常见问题与排查)
- [质量门禁](#质量门禁)
- [README 同步规范](#readme-同步规范)
- [License](#license)

## Liora 是什么？

**Liora** 是一套用于构建精致桌面应用的 **Rust + GPUI 原生组件 SDK**。它提供顶层 `liora` facade crate，同时把核心运行时、主题 token、组件、图标、系统托盘、打包元数据和 GitHub Release 更新流程拆成独立模块，方便不同规模的应用接入。

Liora 明确不是 Web 外壳：

- 不使用 Tauri runtime；
- 默认 SDK 和原生控件不引入 WebView、HTML/CSS/DOM 或浏览器运行时；需要嵌入网页的下游应用可单独依赖 `liora-webview`；
- 不使用 Web 图表运行时或前端 bundler；
- Gallery 和 Docs 都是真实 GPUI 原生应用，并使用和下游应用相同的公开 SDK 表面。

只有宿主需要网页内容时才显式接入独立 opt-in crate。请使用[独立 WebView 使用说明](crates/liora-webview/README.md)中的本地 path 方式。它不由 `liora` facade 导出，也不用于 Gallery、Docs 或其他控件渲染。Linux 要求 GPUI X11/XWayland 窗口、GTK3 和 WebKitGTK 4.1；此处未在 macOS/Windows 实机验证。网页兼容性取决于系统引擎，不承诺浏览器等价。

## 你可以用 Liora 构建什么？

当你想用 Rust 构建桌面应用，并且需要以下能力时，适合使用 Liora：

| 需求 | Liora 的方案 |
|---|---|
| 原生桌面 UI | GPUI 窗口、GPUI 元素树、原生文本/布局/绘制路径。 |
| 企业级组件覆盖 | 参考 Element Plus 的组件体系，覆盖布局、表单、浮层、导航、数据展示、图表和高级输入。 |
| 一行初始化应用 | `liora::init_liora(cx)` 初始化核心状态、组件服务和 key bindings。 |
| Light/Dark/System 主题 | `ThemeMode`、语义 token、运行时切换和系统外观跟随。 |
| 系统托盘应用 | `liora-tray` 基于 `tray-icon` 和 `muda` 封装稳定命令模型。 |
| 原生发布产物 | `liora-packager` + `xtask package` 校验并生成 Linux、macOS、Windows 的打包计划。 |
| 更新能力 | `liora-updater` 检查 GitHub Releases、选择 asset、校验 SHA-256，并返回明确安装计划。 |

## 工作台 SDK

通过 `liora::components` 或 `liora_components` 导入。把有状态控件以 `Entity<T>` 保存在宿主视图中。

| 组件 | 契约 |
|---|---|
| `MarkdownDocument` / `MarkdownView` / `MarkdownEditor` | 原生 Markdown、标题/目录/脚注导航、任务列表、`latex-rust` 数学和受限 Mermaid 图。`MarkdownEditor` 使用统一富文本输入/选区、带样式虚拟行、保留源码的拆分/合并/列表/格式命令、斜杠菜单、查找替换、移动/折叠及选区感知撤销。表格保留原生单元格输入、行列操作与视觉缩放。持久化仍为 canonical Markdown，图片由宿主授权；不承诺完整 Typora/MarkText/Quiet.md 等价。[能力矩阵](docs/markdown-capability-matrix.md)。 |
| `Transcript` | 稳定 ID 的可变高度虚拟化、原生跟随/脱离、历史前插/重排锚点及可序列化 `TranscriptPosition`。宿主通知行高改变并持有会话存储。 |
| `Composer` | 复用 Input 的原生选区/IME；结构化引用与附件、候选、粘贴 payload、busy 时可继续编辑的草稿，以及宿主 Send/Stop 事件。 |
| `Terminal` | 增量 VT/ANSI 状态、光标、Unicode 单元格、选区、历史、原生文本输入与尺寸事件；使用 MIT 许可的 `vt100 = 0.18.1`，PTY/进程 I/O 全由宿主持有。 |
| `DiffDocument` / `DiffView` | 原生行差异/hunk 审阅、文件行定位和宿主接受/拒绝事件；不会隐式修改文件。 |
| `Splitter` / `DockLayout` | 持久鼠标/键盘尺寸调整、受控面板尺寸、分组标签/分屏、宿主内容和可序列化布局。 |
| `CommandPalette` | 稳定命令 ID、可用性、模糊排序、键盘/鼠标执行，以及与菜单共用的 GPUI action；默认搜索与空结果文案使用 core locale keys，并遵循配置的 translator/fallback。 |
| `CodeEditor` | 可撤销补全编辑、过期结果 token、字面查找/导航/替换、共享渲染快照和 delta 历史；LSP 连接归宿主。 |

Gallery 与 Docs 使用相同原生实现，示例进入 snippet 编译检查。这些是 SDK 积木，不是 Agent 产品：provider 连接、执行权限、会话数据库、下载和子进程管理仍由应用负责。Linux/Xwayland 有针对性的原生渲染与交互 smoke，包括 Markdown 剪贴板/选择和隔离的 IME 组合输入；这不代表 Windows/macOS 原生运行或所有 IME 行为已验证。

## 环境要求

| 项 | 要求 |
|---|---|
| Rust | `rustc 1.95+`，Rust edition 2024。 |
| UI 后端 | 官方 `zed-industries/gpui` 0.3.0，Git 修订固定在根 `Cargo.toml`。 |
| Linux 原生依赖 | GTK3、Wayland/X11、xkbcommon、fontconfig/freetype、Vulkan、ALSA、`pkg-config`；只有显式使用 `liora-webview` 时才额外需要 WebKitGTK 4.1。Fedora 可参考 `scripts/install-fedora-deps.sh`。 |
| macOS | 当前源码要求 macOS 12 或更高版本，构建使用 macOS 26 SDK（Xcode 26）。 |
| Windows | MSVC toolchain；GPUI Windows backend 会通过 `windows-manifest` 提供应用 manifest。 |

## 如何选择依赖方式

大多数应用应该直接依赖顶层 facade：

以下示例假设应用目录与本版本的 `liora` 源码目录并列。已发布的 Liora 0.7.0 SDK 使用 GPUI 0.2.2，须沿用[原版依赖配置](https://github.com/yhyzgn/liora/tree/v0.7.0)。使用 GPUI 0.3 时请引用下方源码路径。

```toml
[dependencies]
liora = { path = "../liora/crates/liora" }
```

只有当你明确需要更窄依赖面时，才直接依赖底层 focused crates：

```toml
[dependencies]
liora-components = { path = "../liora/crates/liora-components" }
liora-core = { path = "../liora/crates/liora-core" }
liora-theme = { path = "../liora/crates/liora-theme" }
liora-icons = { path = "../liora/crates/liora-icons" }
liora-icons-lucide = { path = "../liora/crates/liora-icons-lucide" }
liora-icons-antd = { path = "../liora/crates/liora-icons-antd" }
liora-icons-ionic = { path = "../liora/crates/liora-icons-ionic" }
liora-icons-tabler = { path = "../liora/crates/liora-icons-tabler" }
liora-icons-carbon = { path = "../liora/crates/liora-icons-carbon" }
liora-icons-material = { path = "../liora/crates/liora-icons-material" }
liora-tray = { path = "../liora/crates/liora-tray" }
liora-updater = { path = "../liora/crates/liora-updater" }
liora-packager = { path = "../liora/crates/liora-packager" }
```
宿主需要网页内容时单独添加独立 crate。facade 不会自动引入它。

```toml
[dependencies]
liora-webview = { path = "../liora/crates/liora-webview" }
```

`liora` facade 重新导出了稳定模块名：

```rust
use liora::{components, core, icons, icons_lucide, icons_antd, icons_tabler, theme, tray};
use liora::prelude::*;

#[cfg(feature = "updater")]
use liora::updater;

#[cfg(feature = "packager")]
use liora::packager;
```

如果应用不需要 packaging 或 updater helper，可以关闭默认 feature：

```toml
[dependencies]
liora = { path = "../liora/crates/liora", default-features = false }

# 或者将上一行替换为仅启用 updater 的配置：
# liora = { path = "../liora/crates/liora", default-features = false, features = ["updater"] }
```

## GPUI 依赖与本地 patch 策略

当前工作区将[官方 GPUI](https://github.com/zed-industries/gpui/tree/17109f07a5a7f75b484de73404341b40497c957a) 固定到 `17109f07a5a7f75b484de73404341b40497c957a`。该修订允许使用兼容的 `unicode-properties` 补丁版本。在 Linux 上，显式指定已安装的主字体并回退到中文可变字体时，字重可以正常变化。缺少 GPUI 默认字体 IBM Plex Sans 时，系统默认路径可能始终显示常规字重。依赖字重区分信息的应用请显式选择已安装的字体。`MotionSpring::{Gentle, Snappy, Bouncy}.animation_to(target)` 提供可选的原生弹簧动画；重定向目标时应保持 `with_spring` 的 element ID 稳定，原有 duration-based 动效不变。GPUI 动画包装器遵循 `cx.set_reduce_motion(true)`；这是应用级偏好，并不代表自动读取操作系统偏好。完整变更与平台风险见[升级记录](docs/gpui-latest-upgrade.md)。

Gallery Spinner 与 Docs Spinner 页面共用保留状态的 spring 示例，可重定向目标并显式移除/恢复动画行；Docs 包含编译检查的完整有状态代码。重新挂载的 spring 默认从目标开始，入口位置需显式通过 `.from(...)` 指定。

源码接入与后续发布包的区别见[采用指南](apps/liora-docs/content/pages/adoption.md#dependency-shape)。macOS 要求 12+，构建使用 macOS 26 SDK。

请为 `gpui` 和 `gpui_platform` 指定同一来源和修订。crates.io 和官方 Git 修订的版本号都是 0.3.0，但 Cargo 会将两个来源的类型分开处理。

- 使用 Liora 源码时，复制下例的两项 GPUI 依赖与平台特性。依赖树已统一到相同修订时，可省略 patch。
- 使用相应版本的 SDK 发布包时，Cargo 会保留 `=0.3.0` 的 registry 依赖。请在应用工作区根清单加入[采用指南中的 registry 覆盖配置](apps/liora-docs/content/pages/adoption.md#dependency-shape)，让传递依赖也使用相同的官方 Git 修订。
- 使用已发布的 Liora 0.4.0 时，保留其原始 Zed 修订 `1de16662ee0d704285c524a7753f0f8858e86abf`。

```toml
[package]
name = "acme-notes"
version = "0.2.0"
edition = "2024"
publish = false

[dependencies]
liora = { path = "../liora/crates/liora" }

# 什么时候需要手动添加 gpui？
# 当你的 crate 直接写到这些内容时：
# - gpui::App / Window / Context / Render / RenderOnce
# - gpui::div(), px(), size(), Entity<T>
# - 函数签名中出现 fn render(..., cx: &mut gpui::Context<Self>)
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }

# 什么时候需要手动添加 gpui_platform？
# 最终会打开窗口的 binary crate 使用 gpui_platform::application().run(...) 时需要。
# Enable native image decoding when default features are disabled.
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["image"] }

[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["wayland", "x11", "font-kit"] }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["wayland", "x11", "font-kit"] }

[target.'cfg(target_os = "macos")'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["font-kit"] }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["font-kit"] }

[target.'cfg(target_os = "windows")'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
```

什么时候必须手动添加 `gpui`？看这个例子：

```rust
// 因为这个文件直接使用 gpui 类型和宏，所以需要直接依赖 gpui。
use gpui::{App, Window, div, prelude::*, px};
use liora::components::{Button, Title};

struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(24.0))
            .child(Title::new("Acme Notes").h2())
            .child(Button::new("Create note").primary())
    }
}

fn needs_gpui_app_type(_cx: &mut App) {}
```

什么时候可以不直接使用 `gpui`？如果只是做数据模型、主题值、更新请求或打包元数据 helper，不打开窗口、不写 GPUI 类型签名，就可以只依赖 focused Liora crate。

官方 Wayland 后端由合成器选择全屏输出。[Linux AT-SPI 适配器](docs/accesskit-atspi-backport.md)可正确传达忙碌和禁用状态，仍缺少展开状态、标题层级和当前项属性。


## 快速开始：创建一个 Liora 应用

### 1. 创建应用

```bash
cargo new acme-notes
cd acme-notes
```

### 2. 添加依赖

可以直接复制 [GPUI 依赖与本地 patch 策略](#gpui-依赖与本地-patch-策略) 中的 manifest，也可以先使用这个覆盖 Linux/macOS/Windows 的紧凑版本：

```toml
[package]
name = "acme-notes"
version = "0.2.0"
edition = "2024"
publish = false

[dependencies]
liora = { path = "../liora/crates/liora" }
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
# Enable native image decoding when default features are disabled.
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["image"] }

[target.'cfg(any(target_os = "linux", target_os = "freebsd"))'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["wayland", "x11", "font-kit"] }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["wayland", "x11", "font-kit"] }

[target.'cfg(target_os = "macos")'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["font-kit"] }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["font-kit"] }

[target.'cfg(target_os = "windows")'.dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
```

### 3. 写入 `src/main.rs`

```rust
use gpui::{App, Window, WindowOptions, div, prelude::*, px};
use liora::components::{Button, Card, Space, Tag, Text, Title};
use liora::init_liora;

struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().p(px(24.0)).child(
            Card::new(
                Space::new()
                    .vertical()
                    .child(Title::new("Acme Notes").h2())
                    .child(Text::new("A native Rust desktop app powered by GPUI and Liora."))
                    .child(
                        Space::new()
                            .child(Button::new("New note").primary())
                            .child(Button::new("Import"))
                            .child(Tag::new("Pure Rust").success()),
                    ),
            )
            .title("Welcome")
            .width_lg(),
        )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        // 一次调用完成 theme/config、overlay/message 服务，以及交互控件 key bindings。
        init_liora(cx);

        // Dropping the task would cancel window creation.
        cx.open_window(
            WindowOptions {
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Acme Notes".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| RootView),
        )
        .detach_and_log_err(cx);
    });
}
```

### 4. 运行

```bash
cargo run
```

### 5. 对照完整应用参考

在本仓库中运行：

```bash
cargo run -p liora-gallery
cargo run -p liora-docs
```

`liora-gallery` 是组件展示和应用壳参考；`liora-docs` 是原生文档应用和 Markdown renderer。

## 应用初始化

普通应用推荐使用 facade 入口：

```rust
use gpui::App;
use liora::{FontConfig, FontWeight, Options};
use liora::{ThemeMode, init_liora, init_liora_with_mode, init_liora_with_options};

fn init_default(cx: &mut App) {
    // 推荐默认：跟随系统主题。
    init_liora(cx);
}

fn init_dark(cx: &mut App) {
    // 显式指定启动主题。
    init_liora_with_mode(cx, ThemeMode::Dark);
}

fn init_with_system_font_names(cx: &mut App) {
    // 这里不加载任何字体文件，GPUI 会从操作系统字体中解析这些 family 名称。
    let fonts = FontConfig::system()
        .with_ui_families(["Segoe UI", "MiSans", "Arial"])
        .with_ui_weight(FontWeight::MEDIUM)
        .with_code_families(["JetBrains Mono", "SF Mono", "DejaVu Sans Mono"]);

    init_liora_with_options(cx, Options::system().with_fonts(fonts));
}
```

如果你只依赖 focused components crate，也可以使用对应初始化入口：

```rust
use gpui::App;
use liora_components::{ThemeMode, init_liora, init_liora_with_mode};

fn init_components_only(cx: &mut App) {
    init_liora(cx);
    init_liora_with_mode(cx, ThemeMode::System);
}
```

注意区分：

```rust
// 高层应用初始化：core theme + portals + MessageManager + component key bindings。
liora::init_liora(cx);
liora_components::init_liora(cx);

// 低层 core-only 初始化：适合自定义组件 crate 或自己替换服务时使用。
liora_core::init_liora_with_mode(cx, liora_core::ThemeMode::System);
```

`Config.z_index_base` 是公开 `liora_core::z_index_*` helper 的数值基值（默认 `1000`，偏移为 `+100`、`+200`、`+300`、`+400`）。读取时会将共享有效基值限制在 `u32::MAX - 400`，不会修改配置值。此数值刻度不会设置现有内置 overlay 的层级；参见 [z-index helper 参考](apps/liora-docs/content/pages/theme_system.md#z-index-helper-scale)。

## 窗口启动、系统主题与图标

正式应用建议先用隐藏窗口创建，创建 root view 前附加系统主题观察器，等 `open_window` 任务完成后再激活窗口。这个模式可以降低首帧主题闪烁的风险，也与 Gallery/Docs 的原生应用写法一致。

Linux/FreeBSD 的 GTK 启动提示不依赖配置行顺序：`gtk-application-prefer-dark-theme=true` 优先请求深色变体；`false` 不会把 `gtk-theme-name` 已指定的深色主题强制变浅。未识别到主题名时，显式 `false` 保留浅色回退。

Windows release 构建建议使用与 Zed 相同的 subsystem 设置，这样双击 GUI `.exe` 时不会额外弹出空白命令行窗口：

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
```

`WindowFrameMode::Custom` 遵循 Zed 的 GPUI 兼容模型：Windows/macOS 在创建窗口时通过 `TitlebarOptions::appears_transparent` 隐藏系统标题栏；macOS 另用 `app_owns_titlebar_drag` 接管拖动，同时保留原生窗口可移动性与平铺菜单；Linux/FreeBSD 通过 `WindowDecorations::Client` 使用客户端装饰。因此 Windows/macOS 的 frame mode 变更需要重开窗口生效，而 Linux 可以通过 `request_window_frame_mode` 实时请求 decorations 切换。

Gallery/Docs 切换 frame 时保留同一 root/子实体、导航、搜索和 demo 编辑状态。替代窗口复用当前 `Window::window_bounds()`（含还原位置、尺寸及最大化/全屏状态）、显示器和 rem-size 缩放，不回退到启动默认值。先成功创建替代窗口再移除原窗口；失败则保留原窗口并恢复 frame 选择。当前模式只有 System/Custom，没有独立 Hybrid 模式。`Switch::set_checked` 可同步保留的开关状态，不触发 change 回调。

```rust
use gpui::{App, AppContext, Context, Render, Window, WindowOptions, px, size};
use liora::components::{Title, apply_window_frame_mode, WindowFrameMode};
use liora::core::attach_system_theme_observer;
use liora::{init_liora, startup_maximized_window_bounds};

struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Title::new("Maximized Liora window").h2()
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        init_liora(cx);

        let options = apply_window_frame_mode(
            WindowOptions {
                show: false,
                app_id: Some("acme-notes".into()),
                window_bounds: Some(startup_maximized_window_bounds(
                    cx,
                    size(px(1440.0), px(900.0)),
                )),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Acme Notes".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            WindowFrameMode::System,
        );

        let opening = cx.open_window(options, |window, cx| {
            attach_system_theme_observer(window, cx);
            cx.new(|_| RootView)
        });
        // Wait for the native handle before activating the hidden window.
        cx.spawn(async move |cx| {
            match opening.await {
                Ok(handle) => {
                    let any_handle: gpui::AnyWindowHandle = handle.into();
                    let _ = any_handle.update(cx, |_, window, _| window.activate_window());
                }
                Err(error) => eprintln!("failed to open window: {error:?}"),
            }
        })
        .detach();
    });
}
```

Linux/Wayland 下，任务栏图标由 desktop identity 解析，而不是由应用直接设置 window icon。应用需要让 `WindowOptions.app_id`、`.desktop` 文件和 icon theme 名称保持一致：

```rust
use liora::core::{
    LinuxDesktopIdentity, LinuxDesktopPngIcon, ensure_linux_desktop_identity,
    linux_desktop_entry, linux_desktop_png_icon_path,
};

fn register_linux_identity() {
    let icon_name = "acme-notes";
    let desktop_entry = linux_desktop_entry(
        icon_name,
        "Acme Notes",
        "Native notes app built with Liora",
        icon_name,
    );

    let _ = ensure_linux_desktop_identity(LinuxDesktopIdentity {
        app_id: icon_name,
        desktop_entry: &desktop_entry,
        png_icons: &[LinuxDesktopPngIcon {
            size: 512,
            bytes: include_bytes!("../assets/acme-notes-512.png"),
        }],
    });

    let _icon_path = linux_desktop_png_icon_path(icon_name, 512);
}
```

## liora 下各个模块怎么用

### `liora`

推荐应用依赖。常用导出：

```rust
use liora::{init_liora, init_liora_with_mode, init_liora_with_options};
use liora::{FontConfig, Options, ThemeMode};
use liora::{components, core, icons, icons_lucide, icons_antd, icons_tabler, theme, tray};
```

### `liora-core`

核心运行时、主题配置、窗口 helper、Linux desktop identity、popper/portal 状态、唯一 ID 和主题切换：

```rust
use liora::core::{apply_theme_mode, sync_system_theme, ThemeMode};

fn set_dark(window: &mut gpui::Window, cx: &mut gpui::App) {
    apply_theme_mode(window, cx, ThemeMode::Dark);
}

fn follow_system_again(window: &mut gpui::Window, cx: &mut gpui::App) {
    apply_theme_mode(window, cx, ThemeMode::System);
    sync_system_theme(window, cx);
}
```

### `liora-theme`

语义 token 和共享组件枚举：

```rust
use liora::theme::{ButtonSize, ButtonVariant, Theme};

let light = Theme::light();
let dark = Theme::dark();
let primary_variant = ButtonVariant::Primary;
let large = ButtonSize::Large;
let surface = light.neutral.card;
```

默认浅色/深色的 `text_1`、`text_2`、`text_3` 和 `placeholder`，在 body/card/modal/popover 及其 neutral hover/pressed 表面按透明度合成后，普通文本对比度至少为 4.5:1。禁用态颜色不变；自定义主题、额外叠层、彩色背景及完整无障碍符合性需另行验证。Gallery/Docs 共用 Theme 示例，真实占位符见 Input 示例。

### `liora-components`

可复用原生控件。大多数无状态组件可以 inline 构造：

```rust
use liora::components::{Button, Progress, Space, Tag, Text, Title};

let header = Space::new()
    .vertical()
    .child(Title::new("Deployments").h3())
    .child(Text::new("Production rollout status"))
    .child(Progress::new(72.0).primary().show_text(true))
    .child(Tag::new("Healthy").success());
```

可关闭的 `Tag` 支持 Tab 聚焦和 Enter/Space 激活。标签默认拥有独立 ID；跨 render 重新构造且需要保留关闭按钮焦点时使用 `.id(stable_item_id)`。`on_close` 通知调用方，标签的移除由调用方管理。

有内部状态的控件应放在 `gpui::Entity<T>` 字段里，这样焦点、选区、弹窗状态、文本值才能跨 render 保持稳定：

```rust
use gpui::{AppContext, Context, Entity, Render, Window};
use liora::components::{Input, Switch};

struct SettingsView {
    search: Entity<Input>,
    notifications: Entity<Switch>,
}

impl SettingsView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            search: cx.new(|cx| Input::new("", cx).placeholder("Search settings")),
            notifications: cx.new(|cx| Switch::new(true, cx).aria_label("Notifications")),
        }
    }
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        gpui::div()
            .child(self.search.clone())
            .child(self.notifications.clone())
    }
}
```

### `liora-icons` 与内置图标库

`liora-icons` 提供原生 GPUI `Icon` primitive 与 asset loader。各个内置图标库 crate 都严格沿用 `liora-icons-lucide` 的 API 形状：每个 crate 暴露 `IconName` enum、`IconName::all()`、`IconName::file()`、`IconName::svg_path()`，并实现 `liora_icons::IntoIconPath` 与 `gpui::IntoElement`。`IconName` 会解析为虚拟 `liora-icon://...` 资源路径，因此 release 构建可以只携带 `liora-icons-optimizer` 复制出的实际 SVG，而不是把全部图标嵌进二进制。

可用内置图标库：

| Crate | facade 模块 | 命名规则 | 示例 |
|---|---|---|---|
| `liora-icons-lucide` | `liora::icons_lucide` | upstream kebab-case 转 PascalCase | `IconName::Settings` |
| `liora-icons-antd` | `liora::icons_antd` | 名称 + AntD 风格后缀 | `IconName::SaveOutlined`, `IconName::SaveFilled`, `IconName::SaveTwotone` |
| `liora-icons-ionic` | `liora::icons_ionic` | 基础名、`Outline`、`Sharp` 后缀 | `IconName::Add`, `IconName::AddOutline`, `IconName::AddSharp` |
| `liora-icons-tabler` | `liora::icons_tabler` | outline 使用基础名，filled 使用 `Filled` 后缀 | `IconName::Home`, `IconName::HomeFilled` |
| `liora-icons-carbon` | `liora::icons_carbon` | Carbon 名称扁平化成 PascalCase；每个图标保留一个优先尺寸 | `IconName::Save`, `IconName::CheckmarkFilled` |
| `liora-icons-material` | `liora::icons_material` | Material 24px 风格后缀 | `IconName::Search`, `IconName::SearchOutlined`, `IconName::SearchRound` |

Docs 应用中有独立的 **Icon Libraries** 说明页、单独的 **Icon Optimizer** 指南，以及 `图标库` 导航分组。每个内置图库都有单独页面（`Lucide Icons`、`Ant Design Icons`、`Ionicons`、`Tabler Icons`、`Carbon Icons`、`Material Icons`），页面使用虚拟化 + 自适应 `Grid` 渲染完整图标墙；点击任意正方形图标 item 会复制完整 `IconName` 路径。

图标 primitive 与内置 icon 名称：

```rust
use liora::core::Config;
use liora::icons::Icon;
use liora::icons_lucide::IconName;
use liora::components::Button;

let save = Button::new("Save").primary().icon_start(IconName::Save);
let icon = Icon::new(IconName::Settings).size_units(18.0);

// 其他内置图库使用同一套 Icon API。
let antd_save = Icon::new(liora::icons_antd::IconName::SaveOutlined);
let tabler_home = Icon::new(liora::icons_tabler::IconName::HomeFilled);
```

Button 默认以构造标签作为原生可访问名称，包括 icon-only 和不可用状态。`Button::new("+").aria_label(liora::core::locales::common::add)` 仅覆盖名称，不改变可见字形和布局。名称随当前语言解析；平台原生状态与读屏语音仍需分别进行运行时验证。

标准不透明语义填色按钮在默认、悬停和按下时分别选用黑色或白色标签文字，不改变填色或边框。不涵盖文字按钮、次要按钮、渐变、自定义色、半透明宿主主题或显式着色的图标及子元素。

五种语义文字按钮在内置浅色主题的已知 body/card 背景上，按默认、悬停和按下状态调整前景亮度，保留语义色系、透明默认背景及两种 builder 调用顺序；内置深色已合格前景不变。不承诺未知透明宿主、自定义调色板、显式自定义色、渐变、不可用状态、Default/Tertiary 或显式着色子元素满足 AA。


`Tabs` 用方向键和 Home / End 移动焦点，用 Enter / Space 激活；可编辑模式的关闭和新增是独立控件。业务键、焦点回退和原生标签至面板关联限制见 [Tabs 指南](apps/liora-docs/content/pages/tabs.md)。

图标资源打包自动优化可以在不改业务代码的前提下降低 SVG 资源体积。应用只需要把 optimizer 加为 build dependency，并在已有 Cargo build script 中调用 builder：

```toml
[build-dependencies]
liora-icons-optimizer = "0.4"
```

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .bundle_auto()
        .run();

    // 保留已有 build.rs 逻辑。
}
```

optimizer 会扫描当前应用和可达的 Liora 依赖源码，重建 `target/liora/icons/apps/<app>/assets/liora-icons`，并输出 `target/liora/icons/reports/<app>.md`。宿主业务代码仍然直接使用 `IconName`；生成的 bundle 是打包资源，不是业务 API。打包工具会自动收集这个目录，应用开发者不需要手动复制 SVG，也不需要额外执行打包资源命令。

运行时加载同样是自动的。`IconAssetSource` 会依次查找安装包资源、portable 资源、开发期生成 bundle，以及强类型图标 crate 自带的 `dev=` fallback 路径。helper 生成的 `?dev=` 后缀按单个原样文件系统路径处理：`&` 不作为参数分隔符，`%` 不会被解码。如果虚拟图标最终仍然找不到，Liora 会渲染一个可见占位图标，而不是静默空白。只有排查问题时才需要设置 `LIORA_ICON_DEBUG=1`，它会打印候选路径链路和最终命中/失败结果。

optimizer 只处理 Liora 内置强类型图标库（`liora-icons-lucide`、`liora-icons-antd` 等 `liora-icons-*` 图标包）。开发者自己业务项目中的 SVG 仍然是普通应用资源，不会被 `liora-icons-optimizer` 复制、改写、删除或重命名。业务图标继续按普通 assets 方式使用：

```rust
use liora::icons::{Icon, inline_svg_asset_path};

// 外部或应用打包资源。确保你的 app/packager 会携带这个文件。
let brand = Icon::new("assets/icons/brand-mark.svg").size_lg();
let file_icon = Icon::new("file:///opt/acme/icons/status.svg");

// 很小的静态 SVG payload 可以直接嵌入代码。
let inline = Icon::new(inline_svg_asset_path(
    r#"<svg viewBox="0 0 24 24"><path d="M4 12h16"/></svg>"#,
));
```

如果希望自定义 SVG 在安装包构建时以外部资源挂载，请把它们放在应用自己的 `assets/` 目录，并让打包器复制这个目录。如果希望自定义图库也获得强类型 `IconName` 和 optimizer 支持，科学做法是新增一个类似 `liora-icons-yourpack` 的独立图标包 crate，暴露 `IconName` enum 和固定 SVG 目录；不要把业务资源混放进 `assets/liora-icons`，这个目录保留给内置图标库的自动生成 bundle。

普通生产应用中应避免使用 `IconName::all()`：它会明确告诉 optimizer 打包整个图标库。它适合 Liora Docs 这种图标浏览器页面；普通应用应引用具体的 `IconName::Search` / `IconName::Settings` 变体，让 bundle 保持小体积。

如果应用使用 `gpui_platform::application()` 并渲染内置 SVG payload，建议安装 Liora icon asset source：

```rust
fn main() {
    gpui_platform::application()
        .with_assets(liora_icons::IconAssetSource)
        .run(|cx| {
            liora::init_liora(cx);
            // open windows...
        });
}
```

### `liora-icons-optimizer` 图标优化器

`liora-icons-optimizer` 在 Liora Docs 中有单独页面，因为它属于构建/打包基础设施，而不只是 `Icon` 的渲染选项。当应用使用内置 `IconName` 枚举，并希望发布包里只携带实际引用的 SVG 时，就应该接入它。

接入后流程是自动的：

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .bundle_auto()
        .run();
}
```

关键边界：

- 只扫描 `IconName::Search` 这类内置强类型图标使用点。
- 输出 `target/liora/icons/apps/<app>/assets/liora-icons`，并在 `target/liora/icons/reports` 生成诊断报告。
- 打包流程会自动收集生成资源。
- 业务自己的 SVG（`assets/icons/foo.svg`、`file:///...`、`inline_svg_asset_path(...)`）仍然是普通应用资源，不会被 optimizer 改写。
- 生产代码中避免使用 `IconName::all()`，除非你明确要打包整个图标库。

完整配置、自定义扫描目录、debug 开关、自定义 SVG 边界和自定义强类型图库建议，请看 Docs → `Icon Optimizer`。

### `liora-tray`

系统托盘 facade。`liora-tray` 只提供通用托盘构件；菜单文案、驻留开关、动态图标选择、退出策略等应用行为必须放在宿主应用层，不放在 SDK 里：

`icon_from_rgba` 对可表示的长度不匹配保留准确的 `InvalidRgba` 字节数；所需 RGBA 字节数超出 `usize` 时，返回 `TrayError::BadIcon`（内部为错误种类 `InvalidInput` 的 `BadIcon::OsError`），而不是算术溢出。原生后端的尺寸限制仍然适用。

```rust
use liora::tray::{
    Tray, TrayCommand, TrayConfig, TrayMenuItemSpec, icon_from_png_bytes,
};

fn install_tray() -> liora::tray::Result<()> {
    let icon = icon_from_png_bytes(include_bytes!("../assets/tray-default.png"))?;
    let config = TrayConfig::new("acme-notes")
        .tooltip("Acme Notes")
        .icon(icon)
        .menu(vec![
            TrayMenuItemSpec::action("Show", TrayCommand::Show),
            TrayMenuItemSpec::check("Start at login", TrayCommand::Custom("login".into()), false),
            TrayMenuItemSpec::separator(),
            TrayMenuItemSpec::submenu(
                "Status",
                vec![
                    TrayMenuItemSpec::action("Online", TrayCommand::SetIcon("online".into())),
                    TrayMenuItemSpec::action("Busy", TrayCommand::SetIcon("busy".into())),
                ],
            ),
            TrayMenuItemSpec::separator(),
            TrayMenuItemSpec::action("Quit", TrayCommand::Quit),
        ]);

    let tray = Tray::install(config)?;

    // 在应用事件循环中用 tray.command_for_event(&event) 映射平台菜单事件。
    // Linux/FreeBSD 下需要定期调用 liora::tray::pump_platform_events()。

    drop(tray);
    Ok(())
}
```

### `liora-updater`

适合你自己应用的 GitHub Release 更新流程：

Docs 在应用级保留更新状态和安装计划，隐藏并重建窗口不会重新启动自动请求
关闭后重开 About 不会绕过忙碌保护或重复下载，完成结果会通知重开的窗口

Gallery 与 Docs 区分手动安装说明和已成功启动的安装命令；宿主在后台回收已启动的子进程，不将进程退出当作安装成功。两种终态都不宣称安装完成，也不持续显示忙碌状态。检查/下载请求仍保持原有互斥，两应用的更新状态文案按当前语言解析。

两应用 About 更新面板的错误使用当前主题的 danger 色，保留完整错误文字；其他更新状态保持原 primary 色。Docs About 面板在自身内容视口内滚动，窄窗或矮窗中的长说明不会遮断更新动作的访问；普通文档页继续由原有虚拟列表负责滚动。

示例通过 `private_update_cache_dir` 使用受保护的系统缓存目录；缓存保护校验失败会直接返回错误，不回退到共享临时目录。

```rust
use liora::updater::{
    AssetKind, AssetSelector, Platform, UpdateRequest, Updater, private_update_cache_dir,
};

fn check_for_update() -> Result<(), liora::updater::UpdaterError> {
    let platform = Platform::current().expect("supported desktop platform");
    let request = UpdateRequest::new(
        "acme-notes",
        "v0.4.0",
        platform,
        private_update_cache_dir("acme-notes", "0.4.0", None)?,
    )
    .selector(
        AssetSelector::for_platform(platform)
            .matching_prefix("acme-notes")
            .kind_priority([AssetKind::Installer, AssetKind::RawExecutable]),
    );

    if let Some(update) = Updater::new("acme", "acme-notes")
        .with_checksum_asset_name("SHA256SUMS.txt")
        .prepare_update(&request)?
    {
        println!("new version: {}", update.release.tag);
        println!("asset: {}", update.asset.name);
        println!("install plan: {:?}", update.install_plan);
        // 只有用户明确点击安装时才执行安装动作。
    }

    Ok(())
}
```

### `liora-packager`

可复用的打包元数据与校验 helper。大多数应用可以复制本仓库 `xtask` 模式，也可以直接使用已发布的库：

```rust
use liora::packager::{AppMetadata, validate_app_packaging_layout};

fn validate_release_inputs() {
    let app = AppMetadata::new(
        "acme-notes",
        "com.acme.Notes",
        "Acme Notes",
        "acme-notes",
        "acme-notes",
        "Utility",
        "Native notes application.",
        "acme-notes",
    )
    .with_license("MIT")
    .with_homepage("https://acme.example/notes")
    .with_authors(["Acme Team"])
    .with_publisher("Acme")
    .with_copyright("Copyright © Acme");
    let report = validate_app_packaging_layout(std::env::current_dir().unwrap(), [&app]);
    if !report.is_ok() {
        for error in report.errors {
            eprintln!("{error}");
        }
    }
}
```

## 组件代码示例

### 布局与卡片

```rust
use gpui::{div, px};
use liora::components::{Button, Card, Flex, Space, Statistic, Tag, Text, Title};

let dashboard = Flex::new()
    .gap(px(16.0))
    .child(
        Card::new(
            Space::new()
                .vertical()
                .child(Title::new("Revenue").h3())
                .child(Statistic::new("MRR", "$42,800"))
                .child(Tag::new("+12.4%").success()),
        )
        .width_lg(),
    )
    .child(
        Card::new(
            div()
                .child(Text::new("Ship a native desktop dashboard without a WebView."))
                .child(Button::new("Open report").primary()),
        )
        .title("Summary")
        .hoverable(),
    );
```

### 响应式 Grid

`Grid` 用于图标墙、卡片墙、设置入口等二维布局。`fit_item(...)` 表示 item 尺寸固定、列数随容器宽度自动变化；`fit_columns(n)` 表示列数固定、item 随容器宽度缩放。`GridItem` 默认是正方形。

```rust
use liora::components::{Grid, GridItem, Space, Text};
use liora::icons::Icon;
use liora::icons_lucide::IconName;

let icon_wall = Grid::new()
    .fit_item_md()
    .gap_md()
    .child(GridItem::new(
        Space::new()
            .vertical()
            .align_center()
            .gap_sm()
            .child(Icon::new(IconName::Settings).size_lg())
            .child(Text::new("Settings")),
    ));

let fixed_columns = Grid::new()
    .fit_columns(4)
    .gap_md()
    .child(GridItem::new(Text::new("Scales with column width")));
```

### Button、Tag、Progress 与 toast

```rust
use liora::components::{
    Button, Progress, Space, Tag, toast_error, toast_success,
};

let actions = Space::new()
    .child(Button::new("Save").primary().on_click(|_, _window, cx| {
        toast_success("Saved", cx);
    }))
    .child(Button::new("Delete").danger().on_click(|_, _window, cx| {
        toast_error("Deletion failed in this demo", cx);
    }))
    .child(Tag::new("Draft").warning())
    .child(Progress::new(48.0).show_text(true));
```

### 表单与状态控件

`Textarea` 的 `Focusable::focus_handle(cx)` 聚焦保留的内部编辑器；保存回调可用 `textarea.read(cx).value(cx)` 读取当前文本。Gallery 与 Docs 共用带 **Focus textarea** 和 **Read value** 按钮的基础示例；读取结果原样显示为内存快照，仅在再次读取时更新，不写磁盘。

```rust
use gpui::{AppContext, Context, Entity, Render, Window};
use liora::components::{Button, Checkbox, Form, FormItem, Input, Space};

struct LoginForm {
    email: Entity<Input>,
    remember: Entity<Checkbox>,
}

impl LoginForm {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            email: cx.new(|cx| Input::new("", cx).placeholder("name@example.com").clearable(true)),
            remember: cx.new(|cx| Checkbox::new(true, cx).aria_label("Remember me")),
        }
    }
}

impl Render for LoginForm {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Form::new()
            .child(FormItem::new().label("Email").child(self.email.clone()))
            .child(FormItem::new().label("Remember me").child(self.remember.clone()))
            .child(Space::new().child(Button::new("Sign in").primary()))
    }
}
```

`Mention` 也是输入类有状态组件，应作为 `Entity<Mention>` 保存在父 View 中。候选项的 `value` 是真正写回输入框的机器可读值；用户点击候选或按 `Enter` 时，Liora 会把当前触发符查询替换为 `trigger + item.value + 空格`，然后触发 `on_select`。

```rust
use gpui::{Context, Entity, Render, Window};
use liora::components::{Card, Mention, MentionItem, Space, Text, toast_success};

struct AssigneeField {
    people: Entity<Mention>,
    issue: Entity<Mention>,
}

impl AssigneeField {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            people: cx.new(|cx| {
                Mention::new(
                    vec![
                        MentionItem::new("alice", "Alice Chen").description("Design systems"),
                        MentionItem::new("bob", "Bob Smith").description("Release engineering"),
                    ],
                    cx,
                )
                .placeholder("Type @ to mention a teammate")
                .on_select(|item, _window, cx| {
                    toast_success(format!("Selected @{}", item.value), cx);
                })
            }),
            issue: cx.new(|cx| {
                Mention::new(vec![MentionItem::new("128", "#128 Improve chart hover")], cx)
                    .trigger('#')
                    .placeholder("Type # to reference an issue")
            }),
        }
    }
}

impl Render for AssigneeField {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        Space::new()
            .vertical()
            .child(Text::new("Mention selection writes back to the input value."))
            .child(Card::new(self.people.clone()))
            .child(Card::new(self.issue.clone()))
    }
}
```

例如输入 `hello @al` 后选择 `value = "alice"` 的候选项，会得到 `hello @alice `；设置 `trigger('#')` 后，输入 `fix #1` 并选择 `value = "128"` 会得到 `fix #128 `。

### 导航菜单

```rust
use liora::components::NavigationMenu;
use liora::icons_lucide::IconName;

let menu = NavigationMenu::new()
    .id("main-nav")
    .item("dashboard", "Dashboard", Some(IconName::LayoutDashboard))
    .submenu("settings", "Settings", Some(IconName::Settings), |menu| {
        menu.item("profile", "Profile", None)
            .item("security", "Security", None)
    })
    .on_select(|id, _window, _cx| {
        eprintln!("selected menu item: {id}");
    });
```

垂直模式的 `NavigationMenu` 默认不会创建内部滚动区。将它放进
`Sidebar` 时，应只在 `Sidebar` 上启用 `.scrollable()`，由侧栏统一拥有一个
滚动容器。只有在独立且有边界的菜单场景，才使用
`NavigationMenu::new().scrollable()`；不要把两层滚动容器嵌套起来。

菜单项与子菜单开关可通过原生 Tab 聚焦，并用 Enter/Space 激活。水平和折叠模式的浮层保留嵌套子菜单与分组；不新增方向键导航管理器。

导航行提供具名的原生按钮，当前菜单项公开当前页状态，子菜单按钮公开展开状态。

### `Shell`、`TitleBar` 和 `Sidebar` 应用框架

大多数应用窗口优先使用 `Shell`。它是 Liora 高层应用框架控件，统一管理可选自定义 `TitleBar`、header、左侧 sidebar、右侧 sidebar / inspector、可滚动 main、footer 和 overlay 等区域。只有在需要更底层组合时，才直接使用 `TitleBar`、`Sidebar`、`Container` 和 `AppWindowFrame`。

`NavigationMenu`、`Input` 等有状态组件仍应保存在父 View 的 `Entity<T>` 字段中。下面示例的布局全部由 Liora SDK 组件完成；应用入口仍可以使用 `Context`、`Entity`、`Render`、`Window` 等 GPUI 运行时类型。

```rust
use gpui::{AppContext, Context, Entity, Render, Window};
use liora::components::{
    Button, Card, NavigationMenu, NavigationMenuMode, Shell, ShellOverlayPosition, Sidebar, Space, Text, Title, TitleBar, WindowFrameMode,
};
use liora::core::Config;
use liora::icons::Icon;
use liora::icons_lucide::IconName;

struct AppShell {
    menu: Entity<NavigationMenu>,
}

impl AppShell {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            menu: cx.new(|_| {
                NavigationMenu::new()
                    .id("main-nav")
                    .mode(NavigationMenuMode::Vertical)
                    .default_active("dashboard")
                    .item("dashboard", "Dashboard", Some(IconName::LayoutDashboard))
                    .item("settings", "Settings", Some(IconName::Settings))
            }),
        }
    }
}

impl Render for AppShell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        let theme = cx.global::<Config>().theme.clone();

        Shell::new(
            Card::new(
                Space::new()
                    .vertical()
                    .gap_sm()
                    .child(Title::new("Dashboard").h3())
                    .child(Text::new("Main content goes here.")),
            )
            .no_shadow(),
        )
        .id("acme-shell")
        .mode(WindowFrameMode::Custom)
        .titlebar(
            TitleBar::new()
                .title("Acme Notes")
                .subtitle("Native GPUI app")
                .height_units(52.0)
                .padding_x_units(18.0)
                .gap_units(10.0)
                .actions_gap_units(6.0)
                .window_controls(true)
                .action(Button::new("New").small()),
        )
        .sidebar(
            Sidebar::new()
                .id("app-sidebar")
                .brand("Acme Workspace")
                .brand_subtitle("Native GPUI")
                .logo(Icon::new(IconName::Sparkles).size_units(20.0))
                .expanded_width_units(280.0)
                .header_padding_units(14.0)
                .content_padding_units(8.0)
                .footer_padding_units(12.0)
                .gap_units(8.0)
                .rounded_units(16.0)
                .scrollable()
                .child(self.menu.clone())
                .footer(Text::new("v1.0").sm()),
        )
        .footer(Text::new("Ready").xs())
        .footer_height_units(40.0)
        .header_background(theme.neutral.card)
        .footer_background(theme.neutral.card)
        .body_background(theme.neutral.body)
        .main_background(theme.neutral.card)
        .main_rounded_units(18.0)
        .overlay(Text::new("Saved").xs())
        .overlay_position(ShellOverlayPosition::TopRight)
        .overlay_inset_units(16.0)
        .main_scroll()
        .main_padding_units(24.0)
    }
}
```

页面级 `Container` 的主视口保持在侧栏以外的剩余空间内，不会被宽子内容撑出窗口。可折行文本使用实际可用宽度；固定宽度内容的横向滚动或裁剪策略仍归宿主管理。

需要 Header 折行时启用 `Container::header_height_auto()`；默认仍为固定 48px，后调用的固定高度方法会取代 auto。需要最小高度时设置在 header 内容上。Gallery/Docs 的翻译后主题、语言和 Frame 工具栏可以折行并增长，不覆盖正文；两应用 Container 示例展示同一 API。

### 图表与指标

```rust
use gpui::rgb;
use liora::components::{
    AreaChart, BarChart, ChartPoint, ChartSeries, HeatBar, HeatBarItem, LineChart, PieChart, Sparkline,
};

let revenue = ChartSeries::new("Revenue", [
    ChartPoint::new("Mon", 12.0),
    ChartPoint::new("Tue", 18.0),
    ChartPoint::new("Wed", 16.0),
    ChartPoint::new("Thu", 24.0),
    ChartPoint::new("Fri", 32.0),
]);
let costs = ChartSeries::new("Costs", [
    ChartPoint::new("Mon", 8.0),
    ChartPoint::new("Tue", 9.0),
    ChartPoint::new("Wed", 11.0),
    ChartPoint::new("Thu", 13.0),
    ChartPoint::new("Fri", 15.0),
]);

let line = LineChart::new([revenue.clone(), costs.clone()])
    .show_grid(true)
    .show_axis(true)
    .show_legend(true)
    .show_tooltip(true);

let area = AreaChart::new([revenue.clone()]).show_tooltip(true);
let bars = BarChart::new([revenue.clone(), costs.clone()]).grouped();
let pie = PieChart::new([revenue.clone(), costs.clone()]).show_percentage_labels(true);
let spark = Sparkline::new([3.0, 4.0, 8.0, 6.0, 12.0]).show_last_point(true);

let heat = HeatBar::new([
    HeatBarItem::new("Low", 18, rgb(0x22, 0xc5, 0x5e).into()),
    HeatBarItem::new("Medium", 42, rgb(0xf5, 0x9e, 0x0b).into()),
    HeatBarItem::new("High", 9, rgb(0xef, 0x44, 0x44).into()),
]);
```

### 代码展示与编辑器

```rust
use gpui::{AppContext, Context, Entity, Render, Window};
use liora::components::{CodeBlock, CodeDiagnostic, CodeEditor};

let snippet = CodeBlock::new("cargo run -p liora-gallery")
    .language("bash")
    .copyable(true);

struct EditorView {
    editor: Entity<CodeEditor>,
}

impl EditorView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            editor: cx.new(|cx| {
                CodeEditor::new("fn main() { println!(\"hello\"); }", cx)
                    .language("rust")
                    .diagnostics(vec![CodeDiagnostic::info(1, 1, "Example diagnostic")])
            }),
        }
    }
}

impl Render for EditorView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        self.editor.clone()
    }
}
```

`CodeEditor` v2 将编辑状态放在自己的 native buffer / selection / viewport 分层中，并通过 GPUI `list` 渲染实时高亮的可见行。语法高亮走 Zed 风格路线：tree-sitter 解析 buffer，Liora query 产出兼容 Zed 的 capture name，再由 `CodeEditorSyntaxTheme` 映射为 GPUI text run。`CodeBlock` 仍然是独立的展示控件；后续可以复用同一套高亮引擎，但应用开发时仍应把 CodeBlock 和 CodeEditor 当作两个独立控件使用。请把 CodeEditor 保存在 entity 中；diagnostics、completion 和 hover 建议通过 provider 回调接入，而不是把 SDK 绑定到某个固定 LSP 进程。

当内嵌编辑器需要按产品场景裁剪 chrome、编辑行为、视口行为或扩展面板时，使用 `CodeEditorOptions` 统一配置：

```rust
use liora::components::{
    CodeEditor, CodeEditorHighlightTheme, CodeEditorInlineDiagnostics, CodeEditorOptions,
    CodeEditorWhitespaceMode, CodeTheme,
};

let editor = CodeEditor::new(source, cx)
    .theme(CodeTheme::OneDark)
    .options(CodeEditorOptions {
        read_only: false,
        header: true,
        status_bar: true,
        line_numbers: true,
        current_line_highlight: true,
        rulers: true,
        ruler_column: 100,
        whitespace: CodeEditorWhitespaceMode::Boundary,
        inline_diagnostics: CodeEditorInlineDiagnostics::WarningsAndErrors,
        selection: true,
        copy: true,
        clipboard_editing: true,
        cursor_blink: true,
        drag_selection: true,
        indentation: true,
        history: true,
        reveal_cursor: true,
        scrollbar: true,
        completion_limit: 6,
        diagnostics_limit: 8,
        ..CodeEditorOptions::default()
    })
    .highlight_theme(
        CodeEditorHighlightTheme::new(CodeTheme::Nord)
            .surface(gpui::rgb(0x0f172a).into())
            .chrome_surface(gpui::rgb(0x111827).into())
            .text(gpui::rgb(0xe5e7eb).into())
            .muted_text(gpui::rgb(0x94a3b8).into())
            .interaction(
                gpui::rgb(0x38bdf8).into(),
                gpui::rgb(0x2563eb).opacity(0.32).into(),
                gpui::rgb(0x1e293b).into(),
            ),
    );
```

也可以通过配置文件一次性加载行为配置和 Zed JSON theme family：

```toml
language = "rust"
theme_file = "themes/one.json"
theme_name = "One Dark"
font_size_px = 16
font_weight = 500
line_height_px = 26
height_px = 420
tab_size = 4
soft_tabs = true

[options]
line_numbers = true
rulers = true
ruler_column = 100
whitespace = "boundary"

[layout]
gutter_width_px = 72
content_padding_x_px = 18
row_padding_y_px = 2
viewport_padding_y_px = 18
header_padding_x_px = 18
header_padding_y_px = 10
header_gap_px = 16
panel_padding_x_px = 18
panel_padding_y_px = 10
panel_gap_px = 6

[appearance.syntax.keyword]
color = "#ff79c6ff"
font_style = "italic"
```

```rust
use liora::components::{CodeEditor, CodeEditorConfig};

let config = CodeEditorConfig::load_from_path("assets/editor.toml")?;
let editor = CodeEditor::new(source, cx).config(config);
```

如果产品需要运行时配置面板，文件保存和重新加载触发应由业务应用管理。启动时加载一次；用户保存设置、点击“应用/重新加载”或重启编辑器时，再显式应用新配置：

```rust
let config = CodeEditorConfig::load_from_path("assets/editor.toml")?;
editor.update(cx, |editor, cx| editor.set_config(config, cx));
```

组件不会在后台监视文件。配置解析失败时保留当前编辑器配置，并由业务 UI 提示错误。

内置 tree-sitter 高亮目前覆盖 Rust、TypeScript/JavaScript、SQL、Shell、XML、TOML、YAML、INI/conf、JSON 和 Markdown；未知语言 label 会安全回退为纯文本。

高级布局 builder 是真实渲染输入，不是文档占位。高密度编辑器、审阅面板和大段代码片段可以直接配置行高、缩进指示线和代码块折叠：

```rust
let editor = CodeEditor::new(source, cx)
    .line_height_units(32.0)
    .indent_guides(true)
    .whitespace(CodeEditorWhitespaceMode::Boundary)
    .code_folding(true);
```

启用 `code_folding` 后，CodeEditor 会自动识别常见多行 `{ ... }` 代码块，并在行号旁的 gutter 区渲染折叠箭头。自动识别的折叠块默认展开；点击 gutter 箭头会收起该块，再次点击会展开。只有业务需要额外范围或默认收起范围时，才需要使用 `.fold_range(...)` 或 `.folds(...)` 手动补充。


### 二维码、上传、图片与预览

```rust
use liora::components::{Button, Image, Preview, QrCode, Space, Upload};

let utilities = Space::new()
    .vertical()
    .child(QrCode::new("https://github.com/yhyzgn/liora").show_text(true))
    .child(Image::new("file:///tmp/screenshot.png").width(gpui::px(240.0)))
    .child(Preview::new("file:///tmp/screenshot.png").child(Button::new("Preview image")))
    .child(Upload::new().width_lg());
```

### 虚拟化数据

```rust
use gpui::{Context, IntoElement};
use liora::components::{TableColumn, TreeNode, VirtualizedTable, VirtualizedTree};

fn build_table(cx: &mut Context<MyView>) -> gpui::Entity<VirtualizedTable> {
    let rows = vec![
        ("Liora".to_string(), "Ready".to_string()),
        ("GPUI".to_string(), "Native".to_string()),
    ];

    cx.new(|_| {
        VirtualizedTable::new(
            vec![TableColumn::new("name", "Name"), TableColumn::new("status", "Status")],
            rows.len(),
            move |row, key, _window, _cx| {
                let value = match key.as_ref() {
                    "name" => rows[row].0.clone(),
                    "status" => rows[row].1.clone(),
                    _ => String::new(),
                };
                liora::components::Text::new(value).into_any_element()
            },
        )
    })
}

fn build_tree(cx: &mut Context<MyView>) -> gpui::Entity<VirtualizedTree> {
    cx.new(|cx| {
        VirtualizedTree::new(
            vec![TreeNode::new("root", "Workspace").child(TreeNode::new("src", "src"))],
            cx,
        )
        .show_checkbox(true)
    })
}

struct MyView;
```

## 高级用法

### 运行时主题切换

```rust
use liora::components::{Segmented, SegmentedOption};
use liora::core::{ThemeMode, apply_theme_mode};

fn theme_switcher(current: ThemeMode) -> Segmented {
    Segmented::new(vec![
        SegmentedOption::new("System", "system"),
        SegmentedOption::new("Light", "light"),
        SegmentedOption::new("Dark", "dark"),
    ])
    .value(current.value())
    .on_change(|value, window, cx| {
        if let Some(mode) = ThemeMode::from_value(value.as_ref()) {
            apply_theme_mode(window, cx, mode);
        }
    })
}
```

### 自定义字体且保留系统默认策略

Liora 把 **字体资源加载** 和 **字体族 / 字重选择** 拆成两步：

1. 如果字体已经安装在用户系统里，不需要加载文件，直接用 `FontConfig` 指定有序 family 兜底列表。
2. 如果应用自带私有字体，先用 `load_app_fonts`、`load_fonts_from_dir`、`load_font_assets`、`load_embedded_fonts`，或底层兼容函数 `load_custom_fonts` 注册字体字节。
3. 然后在启动时通过 `Options::with_fonts(...)`，或运行时通过 `set_font_config(...)` 选择 UI/code 字体族和可选默认字重。`with_ui_families(["MiSans", ...])` 只选择 family；如果想让该 family 以 Medium 字重渲染，需要再配置 `with_ui_weight(FontWeight::MEDIUM)`。

代码字体列表为空时使用 SDK 的具体候选栈：Consolas、JetBrains Mono、SF Mono、Menlo、Monaco、Lilex、DejaVu Sans Mono、Liberation Mono、Noto Sans Mono、Ubuntu Mono、Courier New。Gallery/Docs 继承此默认值，保留 MiSans UI 配置。SDK 初始化后按应用缓存默认选择，不在每次 render 枚举；SDK 成功注册字体后会刷新。运行时直接调用 GPUI `add_fonts` 后，请重用原 `FontConfig`、代码列表保持空，再调用 `set_font_config` 刷新默认值，保留原 UI family 和字重配置。显式非空列表仍优先选择首个可用 family，均不可用时保留最后候选；明确的比例字体覆盖不变。

family 名称不会提供字体文件。如果默认候选均不可用，Liora 最后请求 DejaVu Sans Mono，GPUI 仍可能替代为比例字体；需要固定拉丁字符 advance 的宿主应安装或注册真实代码字体。`Monospace` 和 `.ZedMono` 均不会自动供应字体。CJK/emoji 覆盖依赖已安装/注册字体与平台排版。

Gallery Typography 与 Docs Typography 的多语言 Live Demo 共用原生 Paragraph，覆盖 Latin、中日韩、emoji 和组合附加符。`multilingual_font_native_smoke` 对齐应用字体栈、字重和主题字号，检查原生 glyph cluster、非空栅格像素，再等待外部截图握手。需要真实显示后端和兼容字体，不是 headless 或全 Unicode 保证。

固定版本的 Linux/WGPU 后端可能把 Noto Color Emoji 的 COLRv1 字体排版为非零 glyph ID，却显示为空白；原生探针会拒绝这种空 raster。官方 [Noto Color Emoji v2.051 CBDT/CBLC 字体](https://github.com/googlefonts/noto-emoji/tree/v2.051/fonts) 已在隔离字体环境中显示该样例，但这不等于修复仍选择 COLRv1 的系统。兼容字体的发布和选择归宿主管理；Liora 不安装字体，也不修改桌面字体配置。

支持的文件扩展名包括 `ttf`、`otf`、`ttc`、`otc`、`woff`、`woff2`，但真正解析能力由各平台官方 GPUI 后端决定。原生桌面应用优先使用 `ttf` / `otf` / `ttc` / `otc`。在 Linux/WGPU 上，当前 GPUI 的 `fontdb` 路径可能会忽略 WOFF/WOFF2 字节且不返回错误，所以只要某个 family 必须生效，就应该使用 `FontLoadOptions::require_family(...)` 并检查 `FontLoadReport::missing_required_families`。

外部目录按每个根目录完整发现后再注册：子目录不可读时，整个根目录的字体都跳过注册，错误记入 `failures`，不冒充根目录缺失；发现成功后，单个文件读取或注册失败不会阻止后续文件。`ExternalThenEmbedded` 在必需 family 仍不可用时会尝试嵌入资源，即使外部源已增加 `loaded`。应同时检查 `failures` 与 `missing_required_families`；源字节被后端接受不等于成功解析字体或呈现字形。

必需 family 检查在每个加载阶段共用一份可用字体族快照，必需列表为空时不枚举。`ExternalThenEmbedded` 跳过 fallback 时复用外部阶段结果，尝试嵌入加载后重新检查；缺失 family 的顺序、重复项和精确名称匹配保持不变。

#### 只使用系统已安装字体

```rust
use liora::{FontConfig, FontWeight, Options, init_liora_with_options, set_font_config};

fn init_with_system_fonts(cx: &mut gpui::App) {
    init_liora_with_options(
        cx,
        Options::system().with_fonts(
            FontConfig::system()
                .with_ui_families(["Segoe UI", "MiSans", "Arial"]) // 按顺序自动降级。
                .with_ui_weight(FontWeight::MEDIUM)
                .with_code_families(["JetBrains Mono", "SF Mono", "DejaVu Sans Mono"]),
        ),
    );
}

fn switch_to_system_ui_and_monospace_code(cx: &mut gpui::App) {
    set_font_config(
        cx,
        FontConfig::system()
            .with_ui_families(["MiSans", "Segoe UI", "Arial"])
            .with_ui_weight(FontWeight::MEDIUM)
            .with_code_families(["JetBrains Mono", "SF Mono", "DejaVu Sans Mono"]),
    );
}
```

#### 为裸可执行程序内嵌一个小 fallback 字体

```rust
use std::borrow::Cow;
use liora::{
    FontConfig, FontLoadMode, FontLoadOptions, FontWeight, Options,
    init_liora_with_options, load_app_fonts,
};

fn init_with_embedded_font(cx: &mut gpui::App) {
    let report = load_app_fonts(
        cx,
        FontLoadOptions::new(FontLoadMode::Embedded).embedded(
            "Inter-Regular.ttf",
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Regular.ttf").as_slice()),
        ),
    );
    if !report.failures.is_empty() || !report.required_families_available() {
        eprintln!("font load failures: {report:?}");
    }

    init_liora_with_options(
        cx,
        Options::system().with_fonts(
            FontConfig::system()
                .with_ui_families(["Inter", "Segoe UI", "Arial"])
                .with_ui_weight(FontWeight::MEDIUM),
        ),
    );
}
```

#### 安装包优先外部挂载，裸可执行回退内嵌字体

完整字体族通常很大。推荐把一个 Regular 字重内嵌进裸可执行程序，把完整字体族放到安装包或 portable archive 的 `assets/fonts` 目录中。

```rust
use std::{borrow::Cow, path::PathBuf};
use liora::{
    FontConfig, FontLoadMode, FontLoadOptions, FontWeight, Options,
    init_liora_with_options, load_app_fonts,
};

fn font_dirs(app_binary: &str) -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/fonts")];

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            dirs.push(exe_dir.join("assets/fonts"));                       // Windows 安装根目录或 portable 根目录。
            dirs.push(exe_dir.join("..").join("Resources").join("assets/fonts")); // macOS .app。
        }
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    dirs.push(PathBuf::from("/usr/lib").join(app_binary).join("assets/fonts"));

    dirs
}

fn init_with_external_then_embedded(cx: &mut gpui::App) {
    let mut options = FontLoadOptions::new(FontLoadMode::ExternalThenEmbedded).embedded(
        "MiSans-Medium.ttf",
        Cow::Borrowed(include_bytes!("../assets/fonts/MiSans/MiSans-Medium.ttf").as_slice()),
    )
    .require_family("MiSans");

    for dir in font_dirs("my-gpui-app") {
        options = options.external_dir(dir);
    }

    let report = load_app_fonts(cx, options);
    if !report.failures.is_empty() || !report.required_families_available() {
        eprintln!("font load failures: {report:?}");
    }

    // 混合来源示例：UI 使用随应用分发的 MiSans，代码字体使用系统族名。
    init_liora_with_options(
        cx,
        Options::system().with_fonts(
            FontConfig::system()
                .with_ui_families(["MiSans", "Segoe UI", "Arial"])
                .with_ui_weight(FontWeight::MEDIUM),
        ),
    );
}
```

#### 从 GPUI assets 或显式文件加载

```rust
use liora::{load_font_assets, load_font_files, load_fonts_from_dir};

fn register_more_fonts(cx: &mut gpui::App) {
    let asset_report = load_font_assets(cx, ["fonts/Brand-Regular.otf".into()]);
    let dir_report = load_fonts_from_dir(cx, "assets/fonts");
    let file_report = load_font_files(cx, [std::path::PathBuf::from("/opt/my-app/fonts/BrandCode.ttf")]);

    for report in [asset_report, dir_report, file_report] {
        if !report.failures.is_empty() {
            eprintln!("font load failures: {report:?}");
        }
    }
}
```

Liora 自带的 Gallery 和 Docs 把完整 MiSans TTF 字体族分别放在各自应用的 `assets/fonts/MiSans/` 下，并通过 `FontConfig::with_ui_weight(...)` 把应用 UI 默认字重设置为 `FontWeight::MEDIUM`。发布打包明确拆成两种字体变体：`without-fonts` 是默认更小的产物，不携带应用字体文件；`with-fonts` 会在安装包 / portable archive 中挂载外部 `assets/fonts`，并把裸可执行程序用应用的 `embedded-fonts` feature 构建，以提供一个较小的字体 fallback。

### 平台菜单与窗口内可见菜单栏

`Menu` 是共享的命令 descriptor。它既可以注册到 GPUI 官方平台菜单，也可以渲染成窗口内 fallback 菜单栏，还可以复用到命令面板。两者不是同一层：

| 目标 / 环境 | 使用方式 | 说明 |
|---|---|---|
| 接入 OS / 平台菜单语义 | `Menu::register(cx, menus)` | 委托给 GPUI `App::set_menus`。macOS 通常显示在屏幕顶部全局菜单栏；Linux/Wayland/KDE/GNOME 和 Windows 是否可见取决于平台后端/桌面环境，不会自动插入 GPUI 元素树。 |
| 必须在应用窗口内稳定可见 | `MenuBar::new(menus)` | `MenuBar` 是 Liora 可视组件，可放在 `Container` header、`Shell` 区域或自定义 `TitleBar`。 |
| System frame 且接受平台原生行为 | 只调用 `Menu::register(...)` | 适合 macOS 原生体验；部分 Linux/Windows 环境可能看不到窗口菜单。 |
| System frame 但窗口内必须显示菜单 | `Menu::register(...)` + header 中放 `MenuBar` | Gallery 就是这种模式：保留平台菜单注册，同时 header fallback 跨环境稳定可见。 |
| Custom frame / client-side decorations | `Menu::register(...)` + chrome/header 中放可见 `MenuBar` | 自定义标题栏不会让 GPUI 自动把平台菜单注入元素树。 |
| 文档、设置页、预览用例 | `MenuBar` 或单个 `Menu`，并设置 `.perform_builtin_actions(false)` | 避免示例点击时真的退出应用、打开 URL 或写剪贴板。 |

```rust
use gpui::App;
use liora::components::{Menu, MenuBar, MenuItem};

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
    Menu::register(cx, app_menus());
}

fn in_window_menu_bar() -> MenuBar {
    MenuBar::new(app_menus()).perform_builtin_actions(false)
}
```

窗口内菜单栏直接用代码放进根布局，并渲染它的下拉气泡所需的 popover portal：

```rust
use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};
use liora::components::{AppWindowFrame, Container, MenuBar};

fn render_root(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let menu_bar: MenuBar = in_window_menu_bar();

    // MenuBar 下拉气泡，以及所有基于 popover 的 Liora 组件都需要这一层。
    liora::core::render_active_popover_in_window(window, cx);

    AppWindowFrame::new(
        "My App",
        Container::new()
            .header(div().w_full().child(menu_bar))
            .header_height(px(40.0))
            .child("Window body"),
    )
}
```

`Menu::register(...)` 只调用 GPUI 官方 `App::set_menus`；窗口里可见的菜单行来自 `MenuBar::new(...)`。

Gallery 与 Docs 将平台菜单的 **放大 / 缩小 / 重置缩放** 和 **Help → GitHub** 接到应用自己的 GPUI action；Gallery 顶部可见 fallback 也执行同组命令。缩放行为复用 `MenuAction`：只修改当前窗口的 `rem_size`，每次增减 1 px，最小 8 px，重置为 16 px；共享执行器会请求该窗口的下一帧，使所有 SDK caller 不依赖无关输入即可看到变化。这不代表全局字体缩放或固定像素界面的等比例缩放。Help 将 `https://github.com/yhyzgn/liora` 交给 GPUI 平台 URL opener；Docs 仅在 GPUI 无法激活系统菜单的 Linux/FreeBSD 上增加一个本地化 header Help fallback，macOS/Windows 不重复添加。其它 app-owned shell 命令仍待接线；Docs 页面内预览保持无副作用，URL handoff 不代表浏览器页面加载成功。

### 浮层与 portal 渲染

大多数应用只需要 `liora::init_liora(cx)`。如果你自己实现根 shell 并手动管理 overlay layer，应在窗口根部渲染 portal：

```rust
use liora::core::{
    render_active_drawer_in_window, render_active_modal_in_window, render_active_popover_in_window,
    render_active_tooltip_in_window,
};

fn render_overlays(window: &mut gpui::Window, cx: &mut gpui::App) {
    render_active_popover_in_window(window, cx);
    render_active_modal_in_window(window, cx);
    render_active_drawer_in_window(window, cx);
    render_active_tooltip_in_window(window, cx);
}
```

`Tooltip` 在原控件悬停或内部聚焦时显示，不增加 Tab 停靠点，不改变 Button/Input 操作。Escape 仅关闭所属窗口内可见的帮助提示并保留焦点；焦点与指针都离开后才重新武装。指针可跨过定位间距移入提示，保留原有即时显示和 GPUI reduced-motion 淡入。自定义根层须调用 `render_active_tooltip_in_window` 并承载 `PortalLayer`。提示跟随已渲染的锚点边界，并在触发器卸载后退休。原生 Tooltip 角色/名称不代表存在上游未提供的触发器到提示的辅助关系。

使用 Liora `Button` 触发器时，Tab 聚焦后按 Enter/Space 打开 `Popover`；ESC 可从触发按钮或弹层内的交互控件关闭，除非设置了 `.close_on_escape(false)`。关闭（包括 `clear_popover`）时，如果焦点仍在弹层内，会返回原 focus handle；焦点已移到其他控件时不会抢回。包装层不增加额外 Tab 停靠点，也不赋予可编辑触发器按钮键盘语义。手动关闭时请指定稳定 `.id(...)`。

已打开的 Popover 跟随触发器实际绘制的边界。触发器卸载时，即使其他代码仍保留弹层 view，也会清除对应卡片与遮罩；同 ID 的新替代弹层不会被旧锚点清除。Gallery 与 Docs 共用 Tooltip/Popover 的延时移动、移除与恢复用例，可直接操作验证，无需注入应用状态。

普通 `Popover` 内容默认带 16 px 内边距，适合简单文本或卡片气泡，避免内容贴边。如果你的弹层主体本身已经是完整 surface（例如菜单、命令面板、自定义确认框），应移除共享 padding，让主体自己控制宽度、留白、滚动和条目间距：

```rust
use liora::components::{Button, Popover};

let popup = Popover::new(Button::new("Actions"))
    .flush_content()
    .content(|_window, _cx| {
        // 菜单/面板根节点自己控制 min width、padding、scrolling 和 item spacing。
        liora::components::Space::new()
            .padding_md()
            .child(Button::new("Archive"))
            .child(Button::new("Delete").danger())
    });

let roomy_popup = Popover::new(Button::new("Details"))
    .content_padding(gpui::px(20.0))
    .content(|_window, _cx| "Padded plain content");
```

`Dropdown`、`DropdownButton`、`Menu` 子菜单和 `Popconfirm` 已经在内部使用 flush 模式，因此菜单和确认面板在不同 placement 下会保持一致的尺寸和布局节奏。

Dropdown 行使用原生 Menu/MenuItem 语义：`Dropdown::disabled_item(label)` 创建不可执行的禁用项，启用项支持带焦点的上下方向键及 Home/End 导航，也可通过完整的指针点击或 Enter/Space 激活。Tab/Shift+Tab 关闭菜单，并按宿主的正常焦点顺序移动焦点。此行为不涵盖长菜单的滚动或条目自动显现。

### 应用状态留在应用层

不要把产品数据模型放进 `liora-components`。应用状态应存在自己的 GPUI view/entity 中，只把展示值和回调传给组件：

```rust
use gpui::{Context, IntoElement, Render, Window};
use liora::components::{Empty, Table, TableColumn, TableRow, Tag, Text};

struct OrdersView {
    rows: Vec<(String, String)>,
}

impl Render for OrdersView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl gpui::IntoElement {
        if self.rows.is_empty() {
            Empty::new().description("No orders yet").into_any_element()
        } else {
            let rows = self.rows.iter().map(|(id, status)| {
                TableRow::new()
                    .cell("id", Text::new(id.clone()))
                    .cell("status", Tag::new(status.clone()).success())
            });

            Table::new(vec![TableColumn::new("id", "Order"), TableColumn::new("status", "Status")])
                .rows(rows)
                .into_any_element()
        }
    }
}
```

## 国际化与 Locales

Docs 中现在有单独的 `Locales` 页面，完整说明应用级国际化、codegen、运行时切换、fallback 和自定义 Translator。README 这里保留快速接入路径。

Liora 的国际化系统保持低耦合：语言资源放在外部 TOML 文件中，Rust 调用处使用 `locales::empty::description` 这样的类型化 key，运行时翻译后端也可以由应用完全替换。

Docs 的主题选项及“关于 / 更新”面板标题、说明和动作在渲染时解析既有类型化语言 key。切换语言保留主题控件 Entity、选中值和回调；作者编写的文档正文保持其原语言。

`Config::set_locales_config` 方法与独立的 `set_locales_config` 函数都会将当前已存储的 locale 版本递增，并在 `u64::MAX` 饱和；传入配置中的版本值会被忽略。

目录加载采用全部成功后提交的方式：`LocalesMap::load_dir` 与运行时 `load_locales_dir` 在任意文件读取或解析失败时保留原有翻译；运行时失败也不会改变 locale 版本号和已记录的资源目录，可修复文件后重试。成功时仍按已加载的语言整体替换，未出现在目录中的语言保持不变。

适合以下需求：

- 语言包放在 `assets/locales/<locale>.toml`，而不是写死在 Rust 源码里；
- 调用处使用生成的 `locales::section::key` 常量，避免 `"empty.description"` 这种硬编码字符串；
- 运行时通过 `apply_locale(window, cx, locale)` 自由切换语言；
- 支持 fallback locale，以及 Liora 内置核心 fallback 文案；
- 需要通过 `Translator` 接入应用自己的翻译系统。

### 1. 添加语言文件

每个语言一个 TOML 文件。TOML 的嵌套表在内部会被展平成点分隔 key，但 Rust 调用处使用生成模块。

```toml
# assets/locales/zh-CN.toml
[common]
ok = "确定"
cancel = "取消"

[empty]
description = "暂无数据"

[docs]
subtitle = "原生文档"
```

```toml
# assets/locales/en-US.toml
[common]
ok = "OK"
cancel = "Cancel"

[empty]
description = "No data"

[docs]
subtitle = "Native documentation"
```

建议所有语言文件保持相同 key 集合。缺失 key 会依次 fallback 到配置的 fallback locale、Liora 内置核心资源，最后返回 key 路径本身。

### 2. 为当前 package 生成类型化 key

如果是在 Liora workspace 内部应用中使用，可直接引用 `liora-core` 中的共享生成器，并使用 workspace 里的 `toml` 依赖：

```rust
// build.rs
#[path = "../../crates/liora-core/src/locales_codegen.rs"]
mod locales_codegen;

fn main() {
    locales_codegen::generate_locales_from_package("liora_core::Locales");
}
```

```toml
[build-dependencies]
toml.workspace = true
```

如果是依赖 crates.io `liora` 的外部应用，把轻量的 `locales_codegen.rs` helper 放到自己的 `build-support/` 目录，并指向公开的 `liora::Locales` 类型：

```rust
// build.rs
#[path = "build-support/locales_codegen.rs"]
mod locales_codegen;

fn main() {
    locales_codegen::generate_locales_from_package("liora::Locales");
}
```

```toml
[build-dependencies]
toml = "0.8"
```

在应用中 include 生成模块：

```rust
pub mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales_keys.rs"));
}
```

默认扫描当前 package 的 `./assets/locales` 目录，并生成类似以下常量：

```rust
locales::common::ok
locales::empty::description
locales::docs::subtitle
```

如果资源目录不在默认位置，可以在 `Cargo.toml` 中配置。相对路径会从 package root 解析。

```toml
[package.metadata.liora.locales]
paths = ["assets/locales", "../shared/locales"]
```

### 3. 应用初始化时加载资源

```rust
use liora::{Options, init_liora_with_options};

fn setup(cx: &mut gpui::App) {
    let options = Options::system()
        .with_locale("zh-CN")
        .with_fallback_locale("en-US")
        .try_with_locales_dir("assets/locales")
        .unwrap_or_else(|_| Options::system().with_locale("zh-CN"));

    init_liora_with_options(cx, options);
}
```

Gallery 和 Docs 会用 `env!("CARGO_MANIFEST_DIR")` 构造绝对路径，便于打包后的应用定位资源：

```rust
fn app_locales_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/locales")
}
```

### 4. 在 UI 代码中使用 key

对于 Liora 的文本类组件构造器，直接传类型化 key。组件会在 render 阶段解析当前语言，因此运行时切换语言并刷新窗口后，UI 会更新。

```rust
use liora::components::{Button, Empty, Paragraph, Text, Title};

fn content() -> impl gpui::IntoElement {
    gpui::div()
        .child(Title::new(locales::docs::subtitle).h2())
        .child(Text::new(locales::empty::description))
        .child(Paragraph::with_text(locales::common::loading))
        .child(Button::new(locales::common::ok).primary())
        .child(Empty::new().description(locales::empty::description))
}
```

如果目标 API 还不接收 `LocalizedText`，或者你需要立即得到 `SharedString`，使用 `tr(cx, key)`：

```rust
use liora::{locales, tr};

fn window_title(cx: &gpui::App) -> gpui::SharedString {
    tr(cx, locales::common::loading)
}
```

### 5. 运行时切换语言

```rust
use liora::apply_locale;

fn switch_to_english(window: &mut gpui::Window, cx: &mut gpui::App) {
    if let Err(error) = apply_locale(window, cx, "en-US") {
        eprintln!("failed to switch locale: {error}");
    }
}
```

如果目标语言尚未加载，可以使用 `switch_locale_from_dir(window, cx, locale, dir)` 从磁盘加载并切换。

### 6. 替换翻译系统

如果应用已有自己的翻译系统，可以实现 `Translator`，并通过 `Options::with_translator(...)`、`set_translator(...)` 或 `set_shared_translator(...)` 注入。Liora 组件只依赖类型化 `Locales` key；翻译后端仍接收字符串路径，因此可以映射到数据库、远程服务、ICU/Fluent 或任意系统。

```rust
use gpui::SharedString;
use liora::{LocaleId, Translator};

struct AppTranslator;

impl Translator for AppTranslator {
    fn translate(&self, locale: &LocaleId, key: &str) -> Option<SharedString> {
        Some(format!("{}:{}", locale.as_str(), key).into())
    }
}
```

### 使用原则

- 调用处不要硬编码翻译路径，优先使用 `locales::section::key`。
- 组件构造器直接传 key；只有立即需要字符串时才用 `tr(cx, key)`。
- 语言资源保持为外部 TOML 文件，不写进 Rust 代码。
- 应用壳 UI 文案应放进 TOML；Docs 的 markdown 页面正文不强制拆成多语言 markdown，除非产品明确需要。
- 修改 TOML 后重新运行 `cargo check`，让 build script 重新生成类型化 key。
- 如果发布单文件裸可执行程序，应用应通过 `include_str!("../assets/locales/<locale>.toml")` 内嵌一份基础 `LocalesMap`，再让 `try_with_locales_dir(...)` 在安装包 / portable 资源存在时覆盖它，避免下载后的单文件程序显示 `language.label` 这类原始 key。

## 组件清单

| 分类 | 组件 |
|---|---|
| Basic / Layout 基础布局 | `Button`, `ButtonGroup`, `Icon`, `Link`, `Text`, `Title`, `Paragraph`, `SelectableTextGroup`, `Space`, `Grid`, `GridItem`, `Divider`, `Row`, `Col`, `Container`, `Shell`, `Sidebar`, `TitleBar`, `Flex`, `Scrollbar`, `ScrollableMask`, `Splitter`, `DockLayout`, `Affix`, `Backtop` |
| Form 表单 | `Input`, `InputNumber`, `Textarea`, `Checkbox`, `CheckboxGroup`, `Radio`, `RadioGroup`, `Switch`, `Select`, `Slider`, `Form`, `FormItem`, `Rate`, `DatePicker`, `TimePicker`, `DateTimePicker`, `Upload`, `Cascader`, `Transfer`, `ColorPicker`, `Autocomplete`, `InputTag`, `Mention`, `TreeSelect`, `SearchableList`, `OtpInput` |
| Feedback / Overlay 反馈浮层 | `Alert`, `Tooltip`, `Popover`, `Popconfirm`, `Dialog`, `Drawer`, `Message`, `Notification`, `MessageBox`, `Loading`, `Dropdown`, `DropdownButton`, `Preview`, `Tour`, `HoverCard`, `FocusTrap` |
| Navigation 导航 | `NavigationMenu`, `Tabs`, `Breadcrumb`, `Steps`, `PageHeader`, `Anchor`, `Accordion` |
| Data 数据展示 | `Table`, `List`, `VirtualizedTable`, `VirtualizedTree`, `VirtualizedList`, `Progress`, `Skeleton`, `Empty`, `Result`, `Descriptions`, `Timeline`, `Tree`, `Pagination`, `Statistic`, `Segmented`, `Tag`, `Avatar`, `Badge`, `Calendar`, `Carousel`, `Image`, `Watermark`, `Kbd`, `GroupBox`, `StatusBar`, `SettingsPage`, `SettingsGroup`, `SettingsItem` |
| Charts / Metrics 图表指标 | `LineChart`, `AreaChart`, `BarChart`, `PieChart`, `RingChart`, `Sparkline`, `SignalMeter`, `HeatBar`, `SegmentRatioBar`, `CandlestickChart` |
| Editing / Utility 编辑工具 | `CodeBlock`, `CodeEditor`, `QrCode`, `Timer`, `Label`, `Operation`, `Clipboard`, draggable list helpers |
| App shell / Platform 平台 | `Shell`, `AppWindowFrame`, `TitleBar`, `Sidebar`, `WindowFrameMode`, `StatusBar`, `DockLayout`, `Menu` / `MenuBar`, `liora-tray`, Linux desktop identity helpers, package metadata helpers, updater helpers |

`TodoList` 支持不改变任务数据的显示筛选和排序，并开放带统计上下文的头部、空态和底部插槽。`TodoItem` 在鼠标左键按下时立即切换勾选，尾部操作独立于勾选区域。参见 [TodoList 指南](apps/liora-docs/content/pages/todo.md)与 [Clipboard 交互示例](apps/liora-docs/content/pages/clipboard.md)。

### 控件收敛说明

Liora 避免为同一类功能提供重复控件：

- `Drawer` 同时覆盖完整抽屉和轻量面板场景。`Drawer::sheet()` 提供轻量默认尺寸，不再单独暴露 Sheet 控件。
- `Drawer::close(cx)` 只关闭栈顶抽屉；用 `Drawer::close_id(id, cx)` 关闭指定抽屉，不影响其他抽屉。
- 焦点保留在触发控件或底层抽屉内容时，Escape 也仅遵循栈顶抽屉的关闭策略；`close_on_escape(false)` 保留整个栈。打开抽屉不会移动焦点或增加焦点陷阱；仅初始化 core 时，`show` 也会自动安装键盘绑定。
- `Select` 同时覆盖固定选项和可搜索选择。`Select::searchable(...)`、`.multiple()`、分组、禁用项和 footer slot 覆盖原 Combobox 类工作流。
- 布尔设置使用 `Switch`，工具栏或视图模式选择使用 `Segmented` / button-style 选择；原独立 Toggle 控件已移除以避免 API 重复。
- `Checkbox` / `Switch` 保留原生根节点 identity，提供 checked/disabled 语义，支持 Tab/Shift+Tab 与 Enter/Space。每个 `Switch` 及无文本 `Checkbox` 应有明确的 `aria_label`；Checkbox 默认用可见 `label` 作为名称。`set_disabled` 保留实体并将禁用控件移出 Tab 顺序；实际辅助技术状态仍取决于平台 adapter 的映射。
- `Text` 同时覆盖内联文本和轻量应用文档。`Text::document(...)`、`TextBlock`、`Text::markdown(...)` 覆盖 About/Help/Release notes 等原 TextView 类内容。`Text`、`Title`、`Paragraph` 默认可用鼠标自由选中文字；只有装饰性标签或不希望复制的界面文案才调用 `.selectable(false)` 关闭。如果需要跨多个 `Text` 与 `Paragraph` 块连续选择，例如 Release notes、帮助页和文档正文，请使用 `SelectableTextGroup`。

## 原生打包

仓库内打包能力由已发布的 `liora-packager` 库和本地 `xtask` 命令包装提供：

```bash
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo run -p xtask -- package build --all-apps --font-variant without-fonts
cargo run -p xtask -- package ci --app gallery --format platform-defaults --skip-build --font-variant without-fonts
cargo run -p xtask -- package build --all-apps --font-variant with-fonts
cargo run -p xtask -- package ci --app gallery --format platform-defaults --skip-build --font-variant with-fonts
cargo run -p xtask -- package smoke --app gallery --format platform-defaults --font-variant without-fonts
cargo run -p xtask -- package install-smoke --app gallery --format platform-defaults --dry-run --font-variant without-fonts
```

在 macOS 使用 `--format app` 时，`install-smoke --dry-run` 仅写入并打印手动 `.app` 计划，不会执行命令、进行系统级安装或签名。计划使用 product-name bundle，先将其复制到唯一临时目录，再在该副本中将 `Contents/MacOS/<binary>` 检查为普通可执行文件，然后用 `open -W -n` 打开准确的 bundle（`open -W` 会等待用户关闭应用），最后只清理该临时副本。`.app` 不支持 `--execute-install`。

每种字体变体应紧接着构建、打包：`--skip-build` 复用当前 release 可执行文件，不会从独立变体缓存选择或校验嵌入字体特性。`target/packages/` 根目录的 manifest、checksums 和 release notes 会替换所选 app/platform/font-variant 目录的记录，保留其他仍存在且 SHA-256 匹配的产物。保留记录维持原有版本、目标、源码提交和预期签名状态；元数据损坏或保留产物字节变化会使打包失败，不会静默接受。这是本地产物清单，不代表已独立验签或所有条目属于同一发行版本。

当前发布产物覆盖：

| 平台 | 原始可执行程序 | Gallery 安装器/包 |
|---|---|---|
| Linux x64 | `liora-docs`, `liora-gallery` | AppImage、`.deb`、`.rpm`、portable `.tar.gz` |
| macOS arm64 | `liora-docs`, `liora-gallery` | `.dmg` |
| Windows x64 | `liora-docs.exe`, `liora-gallery.exe` | NSIS setup `.exe`、MSI |

GitHub Release 产物选择会忽略大小写跳过 `.app` 目录，避免包内文件覆盖同级下载产物或产生重复的产物索引记录。两种字体变体的原始可执行程序和受支持的 Gallery 安装包仍会保留；portable staging 内部文件仍被排除。

### RPM 正式发布签名配置

由项目所有者在**可信机器上一次性生成**专用发行者密钥，不要在用户安装机器或每次 CI 运行时重新生成。先安装 GnuPG 2.4+ 和 GitHub CLI（`gh`），并确认账号可以管理目标仓库的 Actions secrets/variables。以下步骤在**同一个专用 Bash 会话**中运行，先把示例邮箱替换为自己控制的发布联系地址。

**1. 生成并导出 RSA-4096 签名密钥（OpenPGP v4，有效期两年）：**

```bash
set -euo pipefail
umask 077
RPM_SIGNING_DIR="$(mktemp -d "$HOME/liora-rpm-signing.XXXXXX")"
export GNUPGHOME="$RPM_SIGNING_DIR/gnupg"
mkdir -m 700 "$GNUPGHOME"
RPM_KEY_UID="Liora RPM Release Signing <releases@your-domain.example>"

gpg --batch --pinentry-mode loopback --passphrase '' \
  --quick-generate-key "$RPM_KEY_UID" rsa4096 sign 2y
RPM_FINGERPRINT="$(gpg --batch --with-colons --list-secret-keys "$RPM_KEY_UID" |
  awk -F: '$1 == "fpr" { print $10; exit }')"
[[ "$RPM_FINGERPRINT" =~ ^[[:xdigit:]]{40}$ ]]
gpg --batch --armor --export-secret-keys "$RPM_FINGERPRINT" \
  > "$RPM_SIGNING_DIR/rpm-signing-key.asc"
gpg --batch --armor --export "$RPM_FINGERPRINT" \
  > "$RPM_SIGNING_DIR/RPM-GPG-KEY-liora"
gpg --show-keys --with-fingerprint "$RPM_SIGNING_DIR/RPM-GPG-KEY-liora"
printf 'Fingerprint: %s\nSigning directory: %s\n' "$RPM_FINGERPRINT" "$RPM_SIGNING_DIR"
```

当前原生 RPM 后端不支持输入私钥口令，因此这里生成的是**无口令私钥**。目录位于仓库外；不要提交到 Git、输出私钥到日志、作为 Release 附件上传，也不要使用个人日常 GPG 私钥。40 位指纹检查失败时应停止，不要截断更长的指纹。

**2. 核对上面显示的公钥指纹，然后配置仓库 Actions：**

| GitHub Actions 配置 | 填入内容 |
| --- | --- |
| 仓库 **Secret** `LIORA_RPM_SIGNING_PRIVATE_KEY` | `rpm-signing-key.asc` 的完整文本，包含 `BEGIN/END PGP PRIVATE KEY BLOCK`；不是文件路径，也不是公钥 |
| 仓库 **Variable** `LIORA_RPM_SIGNING_FINGERPRINT` | **主密钥**的完整 40 位十六进制指纹；可以公开，不是短 Key ID，也不是另行随机生成的字符串 |

```bash
gh auth login
GH_REPO="yhyzgn/liora" # Change this for your fork.
gh secret set LIORA_RPM_SIGNING_PRIVATE_KEY --repo "$GH_REPO" \
  < "$RPM_SIGNING_DIR/rpm-signing-key.asc"
gh variable set LIORA_RPM_SIGNING_FINGERPRINT --repo "$GH_REPO" \
  --body "$RPM_FINGERPRINT"
gh secret list --repo "$GH_REPO"
gh variable get LIORA_RPM_SIGNING_FINGERPRINT --repo "$GH_REPO"
```

不用 `gh` 时，在 **Settings → Secrets and variables → Actions → Secrets → New repository secret** 新建私钥 secret，在 **Variables → New repository variable** 新建指纹变量。当前工作流读取仓库级配置；仅配置在某个 Environment 下不会生效，除非将 workflow job 显式绑定到该 Environment。Secret 无法读回明文；`gh secret list` 只列名称，`gh variable get` 可以读回公开指纹供核对。

**3. 发布信任信息并离线备份：**通过凭据独立于 GitHub 的项目所有者渠道（例如独立管理的发布网站）公布完整指纹与公钥。同一 GitHub Release 中的公钥和指纹不能互相建立信任。删除本地工作副本前，将私钥导出文件及 `$GNUPGHOME/openpgp-revocs.d/` 中的撤销证书保存在加密离线备份中；同时保护发布 tag 和 workflow 写入权限。后续版本复用同一身份；到期前续期并重新导出、更新 Secret 和公钥，或有计划地轮换两个配置项并独立公告新指纹。完整的本地构建、续期、轮换及 CI 验证说明见[签名策略](packaging/signing-policy.md#rpm-build-and-release-signing)。

用户安装前应先独立核对指纹，再执行 `sudo rpm --import RPM-GPG-KEY-liora`，并要求 `rpmkeys --define '_pkgverify_level all' --checksig ./package.rpm` 成功后才安装。Fedora/RHEL 使用 `sudo dnf --setopt=localpkg_gpgcheck=1 install ./package.rpm`，openSUSE/SLES 使用 `sudo zypper install ./package.rpm`。更新器不会自动导入信任或重签下载包；Fedora 的 `rpm-setup-autosign` 只配置本地 `rpmbuild`，已发布的 v0.5.0 产物保持原样。

打包规则：

- 应用保持纯 Rust + GPUI 原生；
- app 图标、托盘图标、状态图标放在各自 app-owned asset 目录中；
- 使用 `liora-packager`/`xtask` 管理 package metadata，不引入 Web runtime；
- Windows app build script 只嵌入 icon/file metadata；GPUI Windows backend 已经提供 application manifest。

## 常见问题与排查

### Cargo 解析出了两份 GPUI

先在 `Cargo.lock` 对比两份 GPUI 的来源和修订。使用依赖 GPUI `=0.3.0` 的 SDK 发布包时，请在应用工作区根清单加入以下 patch。

```toml
[patch.crates-io]
gpui = { git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a" }
```

用以下命令确认：

```bash
cargo tree -i gpui
cargo tree -p gpui
```

### `use of unresolved crate gpui` 或 `gpui_platform`

当你的 binary crate 命名 GPUI 类型或启动 app runtime 时，需要直接加依赖：

```toml
[dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
# Enable native image decoding when default features are disabled.
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["image"] }
```

### Linux 缺 GTK、Wayland、X11、Vulkan、ALSA 或字体包导致构建失败

安装平台原生依赖。Fedora-like 系统可参考并调整：

```bash
scripts/install-fedora-deps.sh
```

Debian/Ubuntu-like 系统需要安装等价的 `libgtk-3-dev`、Wayland/X11/xkbcommon、fontconfig/freetype、Vulkan、ALSA 和 `pkg-config` 包。

### 标题栏图标正常，但 Linux 任务栏图标空白

Wayland 下需要注册 desktop identity，并让 `WindowOptions.app_id` 与 desktop entry/icon name 一致。Compositor 会通过 `.desktop` 和 icon theme 解析任务栏图标。

```rust
WindowOptions {
    app_id: Some("acme-notes".into()),
    ..Default::default()
}
```

### Dark/System 主题启动时闪一下

窗口使用 `show: false` 创建，在 `open_window` 回调一开始调用 `attach_system_theme_observer(window, cx)`，并在 `open_window` 任务返回窗口句柄后调用 `window.activate_window()`。

Linux/FreeBSD 的 GPUI 窗口外观没有单独的就绪标志。创建窗口前，应用外观为 Light 时会参考同步桌面提示。挂接后以窗口快照为准，即使此时桌面 portal 还未返回，窗口仍显示 Light。过期的 GTK 提示可能覆盖已到达的浅色初值，首次读取与订阅之间的变化也可能丢失。请为每个窗口挂接观察器，要求首帧指定主题的应用可使用固定模式。

### Input 文本或焦点每次 render 后重置

把有状态控件放在 `gpui::Entity<T>` 字段中，不要在每次 render 中重新构造：

```rust
struct ViewState {
    input: gpui::Entity<liora::components::Input>,
}
```

### toast macro panic，提示缺少 `MessageManager`

使用 `liora::init_liora(cx)` 或 `liora_components::init_liora(cx)`。如果你刻意只使用 `liora_core`，需要自己初始化组件服务后再调用 toast helpers。

### Windows 链接失败，提示重复 `MANIFEST` resource

使用 GPUI Windows backend 时，不要在 app `build.rs` 中再嵌入 Windows Common Controls manifest。只嵌入 icon 和 file metadata；Windows 下 `gpui_platform` 会启用 GPUI 的 `windows-manifest` feature。

### Release package 里文件太多

GitHub Release assets 只上传面向用户的 raw binaries、installers/packages 和 `SHA256SUMS.txt`。生成的 notes/config 文件应放在 release body 或 CI artifacts 中，不作为用户下载资产。

### 下一步应该读哪些文档？

- `apps/liora-docs/content/pages/quick_start.md`：接入说明。
- `apps/liora-docs/content/pages/theme_system.md`：启动主题和窗口行为。
- `apps/liora-docs/content/pages/packaging_workflow.md`：发布打包流程。
- `apps/liora-gallery/src/demos/`：逐组件使用示例。

## 质量门禁

仓库贡献者检查、CI、原生打包和 SDK 发布统一使用 Rust 1.100.1。通过 rustup 运行时，`rust-toolchain.toml` 会自动选择该版本及 `rustfmt`；升级时须同步更新工作流中的 action 版本固定值。此贡献者工具链固定不改变上文的下游 Rust 版本要求。

发布或提交变更前运行：

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo check -p liora-docs --bin check_snippets
cargo doc --workspace --no-deps
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo run -p xtask -- package ci --app gallery --format platform-defaults --dry-run --skip-build
cargo run -p xtask -- package install-smoke --app gallery --format platform-defaults --dry-run
```

Release 构建还应运行：

```bash
cargo build --workspace --release
cargo run --release -p xtask -- package validate
cargo run --release -p xtask -- package release-readiness
```

## 设计原则

- **Native first**：所有组件走 GPUI 元素树、原生文本、原生输入和原生绘制路径。
- **应用级默认值**：主题、浮层、消息、键盘和选择行为通过一次初始化完成。
- **组合优先**：组件暴露 builder 风格 API；产品数据和页面组合留在应用层。
- **Token 驱动视觉**：Light/Dark/System 主题使用语义 token 管理表面、文本、边框、遮罩和交互状态。
- **性能感知数据 UI**：图表和虚拟化视图包含降采样、hit testing、缓存上限和可视区域渲染模式。

## 运行时模型

`liora::init_liora(cx)` 是使用 facade crate 时推荐的应用入口。它会初始化 Liora core/theme 状态、全局组件服务，以及交互控件 key bindings。

当产品需要显式选择启动主题时，使用 `liora::init_liora_with_mode(cx, ThemeMode::Light | ThemeMode::Dark | ThemeMode::System)`。运行时主题切换使用 `liora_core` 或 facade `core` 模块中的 `apply_theme_mode(window, cx, mode)`。

字体默认保持系统原生：Liora 不默认加载品牌字体，也不会把整个 UI 映射到 Zed 专用字体别名。自定义字体通过有序 `FontConfig` 兜底列表、`Options`、`load_app_fonts`、`load_fonts_from_dir`、`load_font_assets`、`load_embedded_fonts`、底层 `load_custom_fonts` 和 `set_font_config` 显式启用。

`Input`、`Switch`、`Select`、`TreeSelect`、`CodeEditor` 和虚拟化视图等有状态控件应放在 `gpui::Entity<T>` 字段中，以便焦点、展开状态、选区、滚动状态和文本值在重渲染后保持稳定。`CodeEditor` v2 自己持有 buffer / selection / viewport 状态并使用可见行渲染，不要在 render 中临时重建。

## 技术创新点

- **一条依赖完成接入**：`liora` facade 重新导出常用 SDK 模块，应用 manifest 不需要零散添加多个 Liora crate。
- **一次性应用初始化**：`init_liora(cx)` 集中处理 core 配置、组件服务和键盘绑定。
- **原生 Markdown 文档**：Docs app 把 Markdown 内容渲染为 Liora/GPUI 节点，并检查外部 Rust 片段。
- **无浏览器层的原生图表**：图表使用 Rust 数据结构、GPUI paint path、hit testing 和降采样。
- **应用壳能力覆盖**：托盘常驻、toast、主题切换、可搜索组件导航和真实布局都在原生应用中验证。
- **打包意识内建**：安装器信息、manifest、checksum、backend config 和 dry-run 安装计划与代码一起验证。

## README 同步规范

以后任何代码改动都必须先问：**README 是否需要同步修改？**

当你修改以下内容时，必须在同一个变更中更新 `README.md` 和 `README.zh-CN.md`：

- public crate 名称、feature 或依赖说明；
- GPUI revision、patch 策略或平台 feature flags；
- 初始化 API、主题行为、字体、图标、窗口启动或托盘行为；
- 组件名称、主要组件 API、示例或应用壳模式；
- 打包、updater、release assets、CI 命令、MSRV 或排错说明。

如果 README 不需要变化，也要在最终变更说明中明确写出“不需要同步 README”。

## 贡献

提交 PR 前请阅读 `CONTRIBUTING.md`。关键边界：

- 保持 Liora 为纯 Rust + GPUI 原生；
- 不引入 Tauri、WebView、HTML/CSS/DOM、browser runtime 或 web chart shell；
- 不把产品数据模型或页面级 helper 放进 `liora-components`；
- 保持 Gallery、Docs、snippets、tests 和中英文 README 与公开行为同步。

## License

Copyright 2026 Liora Contributors。Liora 自有代码采用 [Apache License 2.0](LICENSE.md)，允许商用和集成到闭源应用。再分发时请附上许可证、标明修改过的文件并保留适用的声明。第三方代码、字体和图标仍适用各自的许可。旧版本请查看该版本随附的条款。

WinGet 包名为 `Liora.Gallery`，仅从 v0.7.0 起收录官方 Windows `without-fonts` 安装包。v0.6.1 及更早版本仍适用原条款，不纳入收录范围。
