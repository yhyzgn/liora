<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/liora-logo.svg">
    <img src="assets/liora-logo.svg" alt="Liora — pure Rust + GPUI native UI component library" width="220">
  </picture>

  <p><strong>Enterprise-grade native UI components for Rust desktop applications.</strong></p>
  <p>Pure Rust. GPUI native by default. Element Plus-inspired APIs. No Tauri or browser app shell; WRY is a separate opt-in crate.</p>

  <p>
    <a href="README.zh-CN.md">简体中文</a>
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

## Table of contents

- [What is Liora?](#what-is-liora)
- [What you can build](#what-you-can-build)
- [Workbench SDK](#workbench-sdk)
- [Requirements](#requirements)
- [Choose the right dependency setup](#choose-the-right-dependency-setup)
- [GPUI dependency and local patch policy](#gpui-dependency-and-local-patch-policy)
- [Quick start: create a Liora app](#quick-start-create-a-liora-app)
- [Application initialization](#application-initialization)
- [Window startup, system theme, and icons](#window-startup-system-theme-and-icons)
- [Using the Liora modules](#using-the-liora-modules)
- [Component examples](#component-examples)
- [Advanced usage](#advanced-usage)
- [Internationalization and locales](#internationalization-and-locales)
- [Component catalog](#component-catalog)
- [Native packaging](#native-packaging)
- [Troubleshooting](#troubleshooting)
- [Quality gates](#quality-gates)
- [Technical differentiators](#technical-differentiators)
- [Documentation maintenance rule](#documentation-maintenance-rule)
- [License](#license)

## What is Liora?

**Liora** is a native Rust + GPUI component SDK for building polished desktop applications. It provides a one-stop `liora` facade crate plus focused modules for core runtime setup, theme tokens, components, icons, tray integration, package metadata, and GitHub Release update flows.

Liora is intentionally not a web application shell:

- no Tauri runtime;
- no WebView, HTML/CSS/DOM, or browser runtime in the default SDK or native controls; a separate optional `liora-webview` crate is available for explicit downstream embedding;
- no web chart runtime or frontend bundler;
- Gallery and Docs are real native GPUI applications that use the same public SDK surface as downstream apps.

For host-owned web content, explicitly add the standalone opt-in `liora-webview` crate. Use the local path form documented in the [crate guide](crates/liora-webview/README.md). It is not re-exported by `liora` and is not used by Gallery, Docs, or other controls. Linux requires a GPUI X11/XWayland window, GTK3, and WebKitGTK 4.1; macOS and Windows native behavior remains unverified. Compatibility follows the installed system engine, not browser equivalence.

## What you can build

Use Liora when you want a Rust desktop app with:

| Need | Liora answer |
|---|---|
| Native desktop UI | GPUI windows, GPUI element trees, native text/layout/paint paths. |
| Enterprise component coverage | Element Plus-inspired components across layout, forms, overlays, navigation, data display, charts, and advanced inputs. |
| One-line app initialization | `liora::init_liora(cx)` initializes core state, component services, and key bindings. |
| Light/Dark/System theming | `ThemeMode`, semantic tokens, runtime switching, and system appearance tracking. |
| System tray apps | `liora-tray` wraps `tray-icon` and `muda` with stable app commands. |
| Native release artifacts | `liora-packager` + `xtask package` validate and generate package plans for Linux, macOS, and Windows. |
| Updater integration | `liora-updater` checks GitHub Releases, selects assets, verifies SHA-256, and returns explicit install plans. |

## Workbench SDK

Import these controls through `liora::components` or `liora_components`. Keep stateful controls as `Entity<T>` fields in the host view.

| Component | Contract |
|---|---|
| `MarkdownDocument` / `MarkdownView` / `MarkdownEditor` | Native Markdown with heading/TOC and footnote navigation, tasks, `latex-rust` math and restricted Mermaid diagrams. `MarkdownEditor` uses one rich input/selection owner, styled virtual rows, source-preserving split/join/list/format commands, slash commands, find/replace, move/fold and selection-aware undo. Tables retain native cell editing, row/column operations and visual resizing. Canonical Markdown and host-approved images remain authoritative; full Typora/MarkText/Quiet.md parity is not claimed. [Capability matrix](docs/markdown-capability-matrix.md). |
| `Transcript` | Keyed variable-height virtualization, native tail following/detachment, prepend/reorder anchors, and serializable `TranscriptPosition`. Notify changed row heights and retain session storage in the host. |
| `Composer` | Existing Input selection/IME, structured references and attachments, candidates, paste payloads, editable busy drafts, and host-owned Send/Stop events. |
| `Terminal` | Incremental VT/ANSI state with cursor, Unicode cells, selection, scrollback, native text input and size events. Uses MIT-licensed `vt100 = 0.18.1`; the host owns all PTY/process I/O. |
| `DiffDocument` / `DiffView` | Native line/hunk review, file-line locations and host-owned accept/reject events; no implicit file changes. |
| `Splitter` / `DockLayout` | Persistent pointer/keyboard resizing, controlled pane sizes, grouped tabs/splits, host-rendered content and serializable layouts. |
| `CommandPalette` | Stable command IDs, availability, fuzzy ranking, keyboard/pointer execution and shared GPUI actions with menus; default search/empty-result text uses core locale keys and the configured translator/fallback. |
| `CodeEditor` | Undoable completion edits, stale-response tokens, literal search/navigation/replacement, shared render snapshots and delta history. The host owns LSP connections. |
| `PdfDocument` / `PdfReader` | `PdfDocument::from_bytes(title, Vec<u8>) -> Result<PdfDocument, PdfDecodeError>` decodes real PDFs with Hayro, a pure-Rust CPU backend. Run it on a worker: 64 MiB input, 128 MiB retained page/thumbnail rasters, 2048-pixel longest page side. Native navigation, zoom, rotation and tool-state events; the host owns file I/O, search indexing, text selection and annotation persistence. |
| `FindBar` | Native query input and query/previous/next/close events, with host-provided match status. Focused Enter/Shift-Enter/Escape navigate or close without intercepting active IME composition or modified shortcuts; it does not calculate matches. |
| `CandidateBar` | Host-provided candidates, 1–9 visible slots, paging and selection/literal/cancel events. Explicit focus enables arrows, PageUp/PageDown, number keys, Space, Enter and Escape; no IME engine, dictionaries or automatic host-text mutation. |

Gallery and Docs expose shared native controls, with compile-checked snippets. These are SDK building blocks, not an Agent product: provider connections, execution permissions, session databases, downloads, and subprocess management remain application responsibilities. Linux/Xwayland evidence covers selected native rendering and interaction smokes, including Markdown clipboard/selection and isolated IME composition; it does not establish Windows/macOS runtime parity or universal IME behavior.

The PdfReader Gallery/Docs demo loads a bundled PDF and offers a native **Open PDF** dialog. It uses a worker-owned `PdfDecoder`: validate metadata once, render the first page, then render only pages requested by the visible viewport. `PdfReaderEvent::PagesRequested` and `set_decoded_page` support incremental delivery without resetting reading position. Gallery fills the right pane; Docs keeps its bounded embedded demo. File selection and reading belong to the demo host, not the SDK. PDF tools expose state/events only; selecting Highlight, Pen or another tool does not itself draw or persist annotations. See [PdfReader documentation](apps/liora-docs/content/pages/pdf_reader.md) and its [worker snippet](apps/liora-docs/content/snippets/pdf_reader/basic.rs).

## Requirements

| Item | Requirement |
|---|---|
| Rust | `rustc 1.95+`, Rust edition 2024. |
| UI backend | Official `zed-industries/gpui` 0.3.0 at the Git revision pinned in `Cargo.toml`. |
| Linux native deps | GTK3, Wayland/X11, xkbcommon, fontconfig/freetype, Vulkan, ALSA, `pkg-config`; WebKitGTK 4.1 is additionally required only when explicitly using `liora-webview`. See `scripts/install-fedora-deps.sh` for a Fedora-oriented baseline. |
| macOS | The current checkout requires macOS 12+ and the macOS 26 SDK (Xcode 26). |
| Windows | MSVC toolchain; GPUI's Windows backend provides the application manifest through `windows-manifest`. |

## Choose the right dependency setup

Most applications should depend on the facade crate:

These examples assume the application and this Liora checkout are sibling directories. The published Liora 0.7.0 SDK uses GPUI 0.2.2. Keep that release on its [original dependency setup](https://github.com/yhyzgn/liora/tree/v0.7.0) and use the source paths below for GPUI 0.3.

```toml
[dependencies]
liora = { path = "../liora/crates/liora" }
```

Use focused crates only when you deliberately want a narrower surface:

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
For host-owned web content add the standalone crate explicitly. The facade leaves it out.

```toml
[dependencies]
liora-webview = { path = "../liora/crates/liora-webview" }
```

The facade re-exports stable module names:

```rust
use liora::{components, core, icons, icons_lucide, icons_antd, icons_tabler, theme, tray};
use liora::prelude::*;

#[cfg(feature = "updater")]
use liora::updater;

#[cfg(feature = "packager")]
use liora::packager;
```

If you do not need packaging or updater helpers in your app dependency graph, turn off facade defaults and re-enable only what you need:

```toml
[dependencies]
liora = { path = "../liora/crates/liora", default-features = false }

# Alternatively, replace the line above with updater-only features:
# liora = { path = "../liora/crates/liora", default-features = false, features = ["updater"] }
```

## GPUI dependency and local patch policy

The workspace pins [official GPUI](https://github.com/zed-industries/gpui/tree/17109f07a5a7f75b484de73404341b40497c957a) at `17109f07a5a7f75b484de73404341b40497c957a`. This revision accepts compatible `unicode-properties` patch versions. On Linux, variable CJK weights work with an installed primary family and a variable CJK fallback. If the GPUI system family (IBM Plex Sans) is missing, text can stay at regular weight. Select an installed family explicitly when weights matter. `MotionSpring::{Gentle, Snappy, Bouncy}.animation_to(target)` exposes opt-in interruptible GPUI springs; keep a stable `with_spring` element ID when retargeting. Existing duration-based effects remain unchanged. GPUI animation wrappers honor `cx.set_reduce_motion(true)`; this is an app-level preference, not automatic OS preference detection. See [upgrade notes and platform risks](docs/gpui-latest-upgrade.md).

Gallery Spinner and the Docs Spinner page share a retained spring example with target retargeting and explicit remove/restore controls. Docs includes a compile-checked stateful example; a remounted spring starts at its target unless `.from(...)` supplies an entrance position.

Use the [adoption guide](apps/liora-docs/content/pages/adoption.md#dependency-shape) for the distinction between source and registry hosts. macOS requires version 12+ and the macOS 26 SDK.

Use the same source and revision for `gpui` and `gpui_platform`. The crates.io package and the official Git checkout both report 0.3.0, but Cargo gives their types different identities.

- With a source checkout of Liora, copy both GPUI entries and the target features below. Omit the patch when the entire graph already uses that revision.
- When using a matching published SDK, Cargo keeps the `=0.3.0` registry dependency. Add the [registry override](apps/liora-docs/content/pages/adoption.md#dependency-shape) to the application workspace root to redirect that dependency to the same official Git revision.
- For Liora 0.4.0 keep the original Zed revision `1de16662ee0d704285c524a7753f0f8858e86abf`.

```toml
[package]
name = "acme-notes"
version = "0.2.0"
edition = "2024"
publish = false

[dependencies]
liora = { path = "../liora/crates/liora" }

# Add gpui manually when your crate mentions gpui types directly:
# - gpui::App / Window / Context / Render / RenderOnce
# - gpui::div(), px(), size(), Entity<T>
# - function signatures such as fn render(..., cx: &mut gpui::Context<Self>)
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }

# Add gpui_platform manually in final binary crates that create native windows
# with gpui_platform::application().run(...).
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

When do you manually add `gpui`?

```rust
// You need a direct gpui dependency because this file names gpui types and macros.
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

When can you avoid direct `gpui` usage? Very small helper crates that only build data models, theme values, update requests, or packaging metadata can depend on focused Liora crates without opening windows or naming `gpui` types.

The official Wayland backend leaves fullscreen output selection to the compositor. The [Linux AT-SPI adapter](docs/accesskit-atspi-backport.md) reports Busy and Disabled correctly. It omits expansion states, heading levels and current-item attributes.

The repository's `.cargo/config.toml` uses the RSProxy sparse mirror for crates.io downloads in this checkout. Pinned Git dependencies are unchanged, and SDK releases still target crates.io.


## Quick start: create a Liora app

### 1. Create the app

```bash
cargo new acme-notes
cd acme-notes
```

### 2. Add dependencies

Paste the manifest from [GPUI dependency and local patch policy](#gpui-dependency-and-local-patch-policy), or start with this compact Linux/macOS/Windows manifest:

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

### 3. Write a minimal `src/main.rs`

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
        // One call initializes theme/config state, overlay/message services,
        // and key bindings for interactive Liora controls.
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

### 4. Run it

```bash
cargo run
```

### 5. Compare with full app references

Inside this repository:

```bash
cargo run -p liora-gallery
cargo run -p liora-docs
```

`liora-gallery` is the component showcase and app-shell reference. `liora-docs` is the native documentation app and Markdown renderer.

## Application initialization

Use the facade entry points for normal app binaries:

```rust
use gpui::App;
use liora::{FontConfig, FontWeight, Options};
use liora::{ThemeMode, init_liora, init_liora_with_mode, init_liora_with_options};

fn init_default(cx: &mut App) {
    // Recommended default: follow the operating system theme.
    init_liora(cx);
}

fn init_dark(cx: &mut App) {
    // Explicit startup mode.
    init_liora_with_mode(cx, ThemeMode::Dark);
}

fn init_with_system_font_names(cx: &mut App) {
    // No font files are loaded here. GPUI resolves these names from the OS.
    let fonts = FontConfig::system()
        .with_ui_families(["Segoe UI", "MiSans", "Arial"])
        .with_ui_weight(FontWeight::MEDIUM)
        .with_code_families(["JetBrains Mono", "SF Mono", "DejaVu Sans Mono"]);

    init_liora_with_options(cx, Options::system().with_fonts(fonts));
}
```

If you depend on focused crates instead of the facade, use the matching component initializer:

```rust
use gpui::App;
use liora_components::{ThemeMode, init_liora, init_liora_with_mode};

fn init_components_only(cx: &mut App) {
    init_liora(cx);
    init_liora_with_mode(cx, ThemeMode::System);
}
```

Important distinction:

```rust
// High-level app setup: core theme + portals + MessageManager + component key bindings.
liora::init_liora(cx);
liora_components::init_liora(cx);

// Lower-level core setup only: use when building a custom component crate or replacing services yourself.
liora_core::init_liora_with_mode(cx, liora_core::ThemeMode::System);
```

`Config.z_index_base` sets the numeric base for the public `liora_core::z_index_*` helpers (default `1000`; offsets `+100`, `+200`, `+300`, `+400`). On read, they clamp one shared effective base to `u32::MAX - 400`, without changing the configured value. This helper scale does not set existing built-in overlay ordering; see the [z-index helper reference](apps/liora-docs/content/pages/theme_system.md#z-index-helper-scale).

## Window startup, system theme, and icons

A production app should create the window hidden, attach system theme tracking before creating the root view, then activate the window after the `open_window` task resolves. This reduces the risk of first-frame theme flicker and mirrors the pattern used by the native Gallery and Docs apps.

On Windows release builds, use the same subsystem setting as Zed so launching the GUI `.exe` does not create a blank console window:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
```

`WindowFrameMode::Custom` follows Zed's GPUI compatibility model: Windows/macOS hide the native titlebar through `TitlebarOptions::appears_transparent` when the window is created; macOS additionally uses `app_owns_titlebar_drag` while keeping native window movability/tiling enabled; Linux/FreeBSD use `WindowDecorations::Client`. That means Windows/macOS frame-mode changes need a window reopen, while Linux can request decorations live through `request_window_frame_mode`.

Gallery and Docs retain the same root/child entities, navigation, search and editable demo state when changing frames. Replacement windows reuse current `Window::window_bounds()` (including restore geometry/maximized/fullscreen state), display and rem-size zoom rather than startup defaults. Create the replacement successfully before removing the original; on failure keep the original window and restore the frame selection. The supported modes are System and Custom, not a separate Hybrid mode. `Switch::set_checked` synchronizes retained toggle state without invoking its change callback.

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

On Linux/Wayland, taskbar icons are resolved by desktop identity (`app_id` + `.desktop` + icon theme), not by setting a window icon directly. Liora exposes helpers used by Gallery/Docs; downstream apps can use the same pattern with app-owned icon assets:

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

## Using the Liora modules

### `liora`

The recommended app dependency. It re-exports:

```rust
use liora::{init_liora, init_liora_with_mode, init_liora_with_options};
use liora::{FontConfig, Options, ThemeMode};
use liora::{components, core, icons, icons_lucide, icons_antd, icons_tabler, theme, tray};
```

### `liora-core`

Core runtime, theme config, window helpers, Linux desktop identity, popper/portal state, unique IDs, and theme switching:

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

Semantic tokens and shared component enums:

```rust
use liora::theme::{ButtonSize, ButtonVariant, Theme};

let light = Theme::light();
let dark = Theme::dark();
let primary_variant = ButtonVariant::Primary;
let large = ButtonSize::Large;
let surface = light.neutral.card;
```

Default light/dark `text_1`, `text_2`, `text_3`, and `placeholder` meet 4.5:1 normal-text contrast after alpha compositing over body/card/modal/popover and their neutral hover/pressed states. Disabled colors are unchanged; custom themes, extra overlays, saturated backgrounds, and full accessibility compliance need separate verification. Gallery/Docs share the Theme sample; real placeholders appear in the Input examples.

### `liora-components`

Reusable native controls. Most stateless components can be built inline:

```rust
use liora::components::{Button, Progress, Space, Tag, Text, Title};

let header = Space::new()
    .vertical()
    .child(Title::new("Deployments").h3())
    .child(Text::new("Production rollout status"))
    .child(Progress::new(72.0).primary().show_text(true))
    .child(Tag::new("Healthy").success());
```

Closable `Tag` controls support Tab focus and Enter/Space activation. Tags have independent default IDs; use `.id(stable_item_id)` when rebuilding a tag across renders to retain its close-button focus. `on_close` notifies the caller; removing the tag remains caller-owned.

Stateful controls should live in `gpui::Entity<T>` fields so focus, selection, popup state, and text values survive renders:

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

### `liora-icons` and bundled icon libraries

`liora-icons` contains the native GPUI `Icon` primitive and asset loader. Bundled icon-library crates follow the same API shape as `liora-icons-lucide`: each crate exposes an `IconName` enum, `IconName::all()`, `IconName::file()`, `IconName::svg_path()`, and implements `liora_icons::IntoIconPath` plus `gpui::IntoElement`. `IconName` resolves to a virtual `liora-icon://...` asset path so release builds can ship only the SVG files copied by `liora-icons-optimizer` instead of embedding every icon in the binary.

Available bundled libraries:

| Crate | Facade module | Naming rule | Example |
|---|---|---|---|
| `liora-icons-lucide` | `liora::icons_lucide` | upstream kebab-case to PascalCase | `IconName::Settings` |
| `liora-icons-antd` | `liora::icons_antd` | name + AntD style suffix | `IconName::SaveOutlined`, `IconName::SaveFilled`, `IconName::SaveTwotone` |
| `liora-icons-ionic` | `liora::icons_ionic` | base, `Outline`, or `Sharp` suffix | `IconName::Add`, `IconName::AddOutline`, `IconName::AddSharp` |
| `liora-icons-tabler` | `liora::icons_tabler` | outline base name, filled uses `Filled` suffix | `IconName::Home`, `IconName::HomeFilled` |
| `liora-icons-carbon` | `liora::icons_carbon` | Carbon name flattened to PascalCase; one preferred size per icon | `IconName::Save`, `IconName::CheckmarkFilled` |
| `liora-icons-material` | `liora::icons_material` | Material 24px style suffixes | `IconName::Search`, `IconName::SearchOutlined`, `IconName::SearchRound` |

The Docs app has a dedicated **Icon Libraries** overview, a separate **Icon Optimizer** guide, and an **Icon library** navigation group. Each bundled library has its own page (`Lucide Icons`, `Ant Design Icons`, `Ionicons`, `Tabler Icons`, `Carbon Icons`, `Material Icons`) rendered as a virtualized responsive `Grid`; clicking any square icon item copies the fully-qualified `IconName` path.

Icon primitives plus bundled icon names:

```rust
use liora::core::Config;
use liora::icons::Icon;
use liora::icons_lucide::IconName;
use liora::components::Button;

let save = Button::new("Save").primary().icon_start(IconName::Save);
let icon = Icon::new(IconName::Settings).size_units(18.0);

// Other bundled libraries use the same Icon API.
let antd_save = Icon::new(liora::icons_antd::IconName::SaveOutlined);
let tabler_home = Icon::new(liora::icons_tabler::IconName::HomeFilled);
```

Buttons use their constructor label as the native accessible name, including icon-only and unavailable controls. Use `Button::new("+").aria_label(liora::core::locales::common::add)` to override only that name without changing the visible glyph or geometry. Names resolve in the current locale; native platform state reporting and screen-reader speech require separate runtime verification.

Standard opaque semantic filled Buttons choose black or white label text for the resting, hovered, and pressed backgrounds without changing fills or borders. This does not cover Text, secondary, gradients, custom colors, translucent host themes, or explicit icon and child colors.

Use `.text().primary()` or `.primary().text()` for the same borderless text button: its resting background is transparent and its label uses the primary color. The same ordering rule applies to `info`, `success`, `warning`, and `danger`.

The five semantic Text variants adjust foreground luminance for normal, hover, and pressed states on the built-in light theme's known body/card backgrounds while retaining their color family and transparent resting background. Already-readable built-in dark colors are unchanged. This does not guarantee AA on arbitrary transparent hosts, custom palettes, explicit custom colors, gradients, inactive controls, Default/Tertiary variants, or explicitly colored children.

`Tabs` uses manual keyboard activation: arrow keys and Home/End move focus, while Enter/Space selects. Editable Close and Add are separate controls. See the [Tabs guide](apps/liora-docs/content/pages/tabs.md) for business keys, focus fallback, and the native tab-to-panel relationship limitation.

Icon bundle auto optimization keeps application code unchanged while reducing packaged SVG resources. Add the optimizer as a build dependency and call the builder from the host application's existing Cargo build script:

```toml
[build-dependencies]
liora-icons-optimizer = "0.4"
```

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .bundle_auto()
        .run();

    // keep existing build.rs logic here.
}
```

The optimizer scans the current app and reachable Liora dependency sources, rebuilds `target/liora/icons/apps/<app>/assets/liora-icons`, and writes `target/liora/icons/reports/<app>.md`. Host code still uses `IconName` directly; the generated bundle is a packaging resource, not an application API. Packaging tools automatically collect that directory, so application developers should not copy generated SVGs by hand or run extra packaging commands.

Runtime loading is also automatic. `IconAssetSource` searches installer resources, portable resources, generated dev bundles, and the typed icon crate's `dev=` fallback path. The helper-emitted `?dev=` suffix is one literal filesystem path: `&` is not a parameter separator and `%` is not decoded. If a virtual icon still cannot be found, Liora renders a visible placeholder icon instead of a silent blank. Set `LIORA_ICON_DEBUG=1` only while debugging to print the candidate path chain and the final hit/miss decision.

The optimizer only handles Liora's bundled typed icon libraries (`liora-icons-lucide`, `liora-icons-antd`, and the other `liora-icons-*` packs). Caller-owned SVGs remain regular application assets and are not copied, rewritten, deleted, or renamed by `liora-icons-optimizer`. Use the normal asset strategy for business icons:

```rust
use liora::icons::{Icon, inline_svg_asset_path};

// External or packaged app asset. Ensure your app/packager ships this file.
let brand = Icon::new("assets/icons/brand-mark.svg").size_lg();
let file_icon = Icon::new("file:///opt/acme/icons/status.svg");

// Tiny static SVG payload embedded in code.
let inline = Icon::new(inline_svg_asset_path(
    r#"<svg viewBox="0 0 24 24"><path d="M4 12h16"/></svg>"#,
));
```

If you want custom SVGs to be mounted outside the executable for installer builds, keep them under your app's normal `assets/` tree and let the packager copy that tree. If you want a first-class custom typed icon pack with optimizer support, create a dedicated `liora-icons-yourpack`-style crate that exposes an `IconName` enum and a known SVG directory; do not mix business assets into `assets/liora-icons`, which is reserved for generated bundled-library resources.

Avoid `IconName::all()` in normal production app code: it intentionally asks the optimizer to bundle a whole icon pack. It is appropriate for icon-browser pages like Liora Docs, but ordinary apps should reference concrete `IconName::Search` / `IconName::Settings` variants so the bundle stays small.

When using raw `gpui_platform::application()`, install the Liora icon asset source if your app uses bundled SVG payloads:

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

### `liora-icons-optimizer`

`liora-icons-optimizer` has its own page in Liora Docs because it is build/packaging infrastructure, not just an `Icon` rendering option. Use it when an application imports bundled `IconName` enums and you want release packages to contain only the SVGs the app actually references.

The integration is automatic after one `build.rs` call:

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .bundle_auto()
        .run();
}
```

Key boundaries:

- It scans typed bundled-icon usage such as `IconName::Search`.
- It writes `target/liora/icons/apps/<app>/assets/liora-icons` and a diagnostic report under `target/liora/icons/reports`.
- Packaging collects the generated resources automatically.
- Caller-owned SVGs (`assets/icons/foo.svg`, `file:///...`, `inline_svg_asset_path(...)`) remain normal application assets and are never rewritten by the optimizer.
- Avoid `IconName::all()` in production code unless you intentionally want the whole icon pack.

See Docs → `Icon Optimizer` for the full setup, custom scan roots, debug switch, custom SVG boundary, and typed custom icon-pack guidance.

### `liora-tray`

System tray facade. `liora-tray` only provides the generic tray primitives; application behavior such as menu labels, residency toggles, dynamic icon choices, and quit policy must live in the host app, not in the SDK:

`icon_from_rgba` preserves exact `InvalidRgba` counts for representable length mismatches. Unrepresentable RGBA byte counts return `TrayError::BadIcon` wrapping `BadIcon::OsError` with `ErrorKind::InvalidInput`, rather than overflowing; native backend limits still apply.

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

    // In your app event loop, map platform menu events with:
    // if let Some(command) = tray.command_for_event(&event) { ... }
    // On Linux/FreeBSD, periodically call liora::tray::pump_platform_events().

    drop(tray);
    Ok(())
}
```

### `liora-updater`

Reusable GitHub Release update flow for your own app:

Docs keeps update status and install plans at application scope when its window is hidden and recreated, without restarting the automatic request
Closing and reopening About does not bypass the busy guard or start a second download; completion is reflected in the reopened window

Gallery and Docs distinguish manual install instructions from a successfully launched installer command. They reap launched processes in the background without treating process exit as installation success. Neither terminal state claims completed installation or remains busy; Check/Download requests retain their existing mutual-exclusion guard. Both apps resolve update-status labels from the active locale.

Both About update panels use the current theme's danger color for errors without replacing the error text; other update states retain their existing primary color. The Docs About panel scrolls within its content viewport so wrapped explanations do not hide the update actions in narrow or short windows. Ordinary Docs pages keep their existing virtualized scroll owner.

The example uses a protected OS cache through `private_update_cache_dir`. Cache-protection failures propagate to the caller; there is no shared temporary-directory fallback.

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
        // Run installation only after a visible user action.
    }

    Ok(())
}
```

### `liora-packager`

Reusable packaging metadata and validation helpers. Most applications will copy the repository's `xtask` pattern, but the library is publishable for custom release tools:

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

## Component examples

### Layout and cards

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

### Responsive grids

`Grid` is for icon walls, card decks, settings tiles, and other two-dimensional layouts. Use `fit_item(...)` when item size should stay stable and the number of columns should adapt; use `fit_columns(n)` when the column count should stay fixed and items should scale. `GridItem` is square by default.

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

### Buttons, tags, progress, and feedback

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

### Forms and stateful controls

`Textarea` exposes its retained editor through `Focusable::focus_handle(cx)`; read the current text in a save callback with `textarea.read(cx).value(cx)`. Gallery and Docs share a Basic example with **Focus textarea** and **Read value** buttons; the latter displays an exact in-memory snapshot that changes only when read again, without writing to disk.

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

`Mention` is also a stateful input-style component. Store it as an `Entity<Mention>` and provide machine-readable item values. When a user clicks a suggestion or presses `Enter`, Liora replaces the active trigger query with `trigger + item.value + trailing space`, then calls `on_select`.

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

For example, typing `hello @al` and selecting the item whose `value` is `alice` produces `hello @alice `. With `trigger('#')`, typing `fix #1` and selecting value `128` produces `fix #128 `.

### Navigation menu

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

Vertical `NavigationMenu` does not create a scroll region by default. When it
is hosted in `Sidebar`, enable `.scrollable()` on the `Sidebar` so the sidebar
owns the single scroll container. For a standalone bounded menu, opt in with
`NavigationMenu::new().scrollable()` instead of nesting both scroll regions.

Items and submenu toggles are native Tab stops and activate with Enter/Space. Horizontal and collapsed popovers retain nested submenus and groups. No directional keyboard manager is added.

Navigation rows expose named native buttons, with current-page state on the active item and expanded state on submenu buttons.

### App shell with `Shell`, `TitleBar`, and `Sidebar`

Use `Shell` for most application windows. It is the high-level Liora app-frame component that owns the common regions: optional custom `TitleBar`, header, left sidebar, right sidebar / inspector, scrollable main content, footer, and overlays. Use `TitleBar` and `Sidebar` directly when you are building a lower-level composition, but prefer `Shell` when you want a single fluent entry point for highly customizable app layout.

Stateful controls such as `NavigationMenu` still belong in the parent view as `Entity<T>` fields. The example below uses only Liora SDK components for layout; application entrypoints may still use GPUI runtime types such as `Context`, `Entity`, `Render`, and `Window`.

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

For page-level `Container` layouts, the main viewport stays within the space remaining beside the sidebar, even with intrinsically wide children. Wrapping text uses that available width; hosts still choose horizontal scrolling or clipping for fixed-width content.

For wrapping headers, opt into `Container::header_height_auto()`; the default remains a fixed 48px, and later fixed-height setters replace auto sizing. Set a minimum on the header content itself when needed. Gallery and Docs let their translated theme/language/frame toolbars wrap and grow without overlapping the body; their Container examples show the same API.

### Charts and metrics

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

### Code display and editor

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

Block-format `CodeBlock` copy controls are named native buttons: Tab / Shift+Tab reaches them, and Enter / Space copies once on release, using the same clipboard and `on_copy` feedback path as a pointer click. `.selectable(false)` does not disable copying; `.copyable(false)` and inline format omit the control. Use a stable `.id(...)` when updating a block's code so its copy focus survives rerenders.

`CodeEditor` v2 keeps editing state in its own native buffer/selection/viewport layers and renders live-highlighted visible rows through GPUI `list`. Syntax highlighting follows the Zed-style route: tree-sitter parses the buffer, Liora queries emit Zed-compatible capture names, and `CodeEditorSyntaxTheme` maps those captures to GPUI text runs. `CodeBlock` remains an independent display component; it can later reuse the same highlighting engine, but applications should still treat CodeBlock and CodeEditor as separate controls. Keep CodeEditor inside an entity, and use provider callbacks for diagnostics, completions, and hover data instead of binding the SDK to a specific LSP process.

Use `CodeEditorOptions` when an embedded editor needs product-specific chrome, editing behavior, viewport behavior, or extension panels:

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

File-driven configuration can load behavior plus a Zed JSON theme family:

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

For runtime configuration panels, keep file persistence and reload triggers in host application code. Load once on startup, then explicitly apply a new config when the user saves settings, clicks Apply/Reload, or restarts the editor:

```rust
let config = CodeEditorConfig::load_from_path("assets/editor.toml")?;
editor.update(cx, |editor, cx| editor.set_config(config, cx));
```

The component does not watch files in the background. If parsing fails, keep the current editor config and surface the error in the host UI.

Built-in tree-sitter highlighting currently covers Rust, TypeScript/JavaScript, SQL, Shell, XML, TOML, YAML, INI/conf, JSON, and Markdown. Unknown language labels safely fall back to plain text.

Advanced layout builders are real render inputs, not documentation-only flags. Use them for dense editors, review panels, and large snippets:

```rust
let editor = CodeEditor::new(source, cx)
    .line_height_units(32.0)
    .indent_guides(true)
    .whitespace(CodeEditorWhitespaceMode::Boundary)
    .code_folding(true);
```

When `code_folding` is enabled, CodeEditor automatically detects common multi-line `{ ... }` blocks and renders fold arrows in the gutter beside the line number. Auto-detected folds start expanded; clicking the gutter arrow collapses the block and clicking it again expands it. Use `.fold_range(...)` or `.folds(...)` only when host code needs additional product-specific ranges or default-collapsed ranges.


### QR code, upload, image, and preview

```rust
use liora::components::{Button, Image, Preview, QrCode, Space, Upload};

let utilities = Space::new()
    .vertical()
    .child(QrCode::new("https://github.com/yhyzgn/liora").show_text(true))
    .child(Image::new("file:///tmp/screenshot.png").width(gpui::px(240.0)))
    .child(Preview::new("file:///tmp/screenshot.png").child(Button::new("Preview image")))
    .child(Upload::new().width_lg());
```

### Virtualized data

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

## Advanced usage

### Runtime theme switcher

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

### Custom fonts without losing system defaults

Liora separates **font resource loading** from **font family / weight selection**:

1. If the family is already installed on the user's system, do not load any file. Set the ordered fallback family list with `FontConfig`.
2. If the app ships private fonts, register bytes first with `load_app_fonts`, `load_fonts_from_dir`, `load_font_assets`, `load_embedded_fonts`, or the low-level `load_custom_fonts` compatibility helper.
3. Then choose the ordered UI/code fallback lists and optional default weights with `Options::with_fonts(...)` at startup or `set_font_config(...)` at runtime. `with_ui_families(["MiSans", ...])` selects a family; use `with_ui_weight(FontWeight::MEDIUM)` when the desired face should render at Medium weight.

An empty code-family list uses the SDK's concrete candidate stack: Consolas, JetBrains Mono, SF Mono, Menlo, Monaco, Lilex, DejaVu Sans Mono, Liberation Mono, Noto Sans Mono, Ubuntu Mono, then Courier New. Gallery and Docs inherit this default and keep their MiSans UI policy. The selected default is cached per initialized app, not enumerated every render; successful SDK font registration refreshes it. After calling raw GPUI `add_fonts` at runtime, reuse your original `FontConfig` with its code list kept empty and reapply it through `set_font_config` to refresh the default without losing UI family or weight settings. Explicit nonempty lists still select the first available family, or their final candidate if none is available, including deliberate proportional overrides.

These names do not supply font files. If no default candidate is available, Liora requests DejaVu Sans Mono as a last resort and GPUI may substitute a proportional font; install/register a concrete code font when fixed Latin advances are required. Neither `Monospace` nor `.ZedMono` provides a font automatically. CJK and emoji coverage remains dependent on installed/registered fonts and platform shaping.

Gallery's Typography page and Docs' Typography multilingual live demo share a native Paragraph with Latin, Chinese, Japanese, Korean, emoji, and a combining accent. `multilingual_font_native_smoke` uses the applications' font stack, weight and theme size, checks native glyph clusters and nonempty raster pixels, then waits for an external screenshot capture handshake. It requires a real display and compatible installed fonts; it is not a headless or all-Unicode guarantee.

On the pinned Linux/WGPU backend, Noto Color Emoji's COLRv1 font can shape into nonzero glyph IDs but render blank. The native probe rejects this empty raster. The official [Noto Color Emoji v2.051 CBDT/CBLC font](https://github.com/googlefonts/noto-emoji/tree/v2.051/fonts) rendered the sample in an isolated font environment; this does not fix a system that still selects COLRv1. Host applications own compatible font distribution/selection. Liora neither installs fonts nor changes desktop font configuration.

Supported file extensions are `ttf`, `otf`, `ttc`, `otc`, `woff`, and `woff2`, but actual parsing is delegated to the official GPUI backend for each platform. Prefer `ttf`/`otf`/`ttc`/`otc` for native desktop apps. On Linux/WGPU, the current GPUI `fontdb` path can ignore WOFF/WOFF2 bytes without returning an error, so use `FontLoadOptions::require_family(...)` and check `FontLoadReport::missing_required_families` whenever a specific family must be active.

External directory discovery is all-or-error for each root: an unreadable subtree skips registration of that root's files and is reported in `failures`; it is not treated as a missing root. Once discovery succeeds, individual file read/registration failures do not stop later files. `ExternalThenEmbedded` retries embedded sources whenever a required family remains unavailable, even if an external source already incremented `loaded`. Inspect both `failures` and `missing_required_families`; an accepted source is not proof of a parsed face or rendered glyphs.

Required-family checks share one available-family snapshot per loading stage and skip enumeration when no families are required. `ExternalThenEmbedded` reuses the external result when fallback is skipped and checks again after attempted embedded loading; missing-family order, duplicates and exact-name matching are preserved.

#### Use only system-installed fonts

```rust
use liora::{FontConfig, FontWeight, Options, init_liora_with_options, set_font_config};

fn init_with_system_fonts(cx: &mut gpui::App) {
    init_liora_with_options(
        cx,
        Options::system().with_fonts(
            FontConfig::system()
                .with_ui_families(["Segoe UI", "MiSans", "Arial"]) // Ordered fallback list.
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

#### Embed a small fallback font into a bare executable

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

#### Prefer packaged external fonts, fall back to embedded bytes

This is the recommended pattern when full font families are large. Keep a small regular face embedded for raw executables, and ship the complete family under `assets/fonts` in installers or portable archives.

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
            dirs.push(exe_dir.join("assets/fonts"));                       // Windows/install root or portable root.
            dirs.push(exe_dir.join("..").join("Resources").join("assets/fonts")); // macOS .app.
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

    // Mixed source example: UI uses the shipped MiSans family, code uses a system family.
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

#### Load from GPUI assets or explicit files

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

For Liora's own apps, Gallery and Docs keep the full MiSans TTF family under each app's `assets/fonts/MiSans/` and set the app UI default to `FontWeight::MEDIUM` through `FontConfig::with_ui_weight(...)`. Release packaging is split into two explicit font variants: `without-fonts` is the default smaller asset and does not bundle app font files; `with-fonts` bundles external `assets/fonts` for installers/portable archives and builds raw executables with the app `embedded-fonts` feature for a small fallback face.

### Platform menus and visible in-window menu bars

`Menu` is the shared command descriptor. It can be registered with GPUI's official platform menu API, rendered as an in-window fallback menu bar, or reused by a command palette. These are intentionally separate layers:

| Goal / environment | Use | Notes |
|---|---|---|
| Register OS/platform menu semantics | `Menu::register(cx, menus)` | Delegates to GPUI `App::set_menus`. On macOS the menu usually appears in the global screen menu bar. On Linux/Wayland/KDE/GNOME and Windows, visibility is platform/backend dependent and it is not inserted into your GPUI element tree. |
| Always show a menu inside the app window | `MenuBar::new(menus)` | `MenuBar` is a Liora visual component. Put it in a `Container` header, `Shell` region, or custom `TitleBar`. |
| System frame, native platform behavior is enough | `Menu::register(...)` only | Good for macOS-native behavior; some Linux/Windows environments may not show a window menu. |
| System frame, but the menu must be visible in the window | `Menu::register(...)` plus a header `MenuBar` | This is what Gallery does: platform registration remains active, while the header fallback is stable across environments. |
| Custom frame / client-side decorations | `Menu::register(...)` plus a visible `MenuBar` in your chrome/header | A custom titlebar does not cause GPUI to inject a menu into your element tree. |
| Docs/settings/preview only | `MenuBar` or a single `Menu` with `.perform_builtin_actions(false)` | Prevents demos from quitting the app, opening URLs, or writing the clipboard. |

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

Render the in-window menu bar by placing `MenuBar` in your root layout and rendering the popover portal used by its dropdowns:

```rust
use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};
use liora::components::{AppWindowFrame, Container, MenuBar};

fn render_root(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let menu_bar: MenuBar = in_window_menu_bar();

    // Required for MenuBar dropdowns and every Liora popover-based component.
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

`Menu::register(...)` only calls GPUI's official `App::set_menus`; the visible in-window row comes from `MenuBar::new(...)`.

Gallery and Docs wire **Zoom In / Zoom Out / Reset Zoom** and **Help → GitHub** from their platform menu descriptors to application-owned GPUI actions; Gallery's visible header fallback also executes these commands. Zoom uses `MenuAction` to change only the current window's `rem_size` by 1 px, with an 8 px minimum and a 16 px reset; the shared executor requests that window's next frame so every SDK caller sees the change without unrelated input. This is not global font scaling or proportional scaling of fixed-pixel UI. Help hands `https://github.com/yhyzgn/liora` to GPUI's platform URL opener; Docs adds one localized header Help fallback only on Linux/FreeBSD, where GPUI cannot activate system menus, and does not duplicate it on macOS/Windows. Other app-owned shell commands remain pending; Docs page previews stay side-effect-free, and URL handoff does not establish browser loading.

### Overlay and portal rendering

Most apps only need `liora::init_liora(cx)`. If you build a custom root shell that manually manages overlay layers, keep portal rendering near the window root:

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

`Tooltip` shows on hover or focus within the original control, without adding a Tab stop or changing Button/Input actions. Escape dismisses only a visible help tooltip in its owning window and preserves focus; it stays dismissed until both focus and hover leave. The pointer can cross the placement gap into the tooltip. Existing immediate display and GPUI reduced-motion-aware fade are retained. Custom roots must call `render_active_tooltip_in_window` and host `PortalLayer`. Help follows rendered anchor bounds and retires when its trigger unmounts. The native tooltip role/name does not imply an unsupported trigger-to-tip accessibility relationship.

With a Liora `Button` trigger, Tab to the button and press Enter/Space to open `Popover`; Escape closes it from the trigger or interactive popup content unless `.close_on_escape(false)` is set. Dismissal, including `clear_popover`, returns focus to the originating handle when focus is still inside the popup, but does not steal focus already moved elsewhere. The wrapper adds no extra Tab stop and does not give editable triggers button keyboard semantics. Use a stable `.id(...)` for manual dismissal.

Open Popovers follow their painted trigger bounds. Unmounting a trigger retires its card and backdrop even if the popup view is retained elsewhere; a replacement popup using the same ID is not cleared. Gallery and Docs share delayed move/remove/reset examples for both Tooltip and Popover, so these lifecycle paths can be exercised without application-state injection.

Plain `Popover` content gets default 16 px padding so simple text/card bubbles are not cramped. If your popup body is already a complete surface (for example a menu, command palette, or custom confirmation panel), remove the shared padding and let that body own its spacing:

```rust
use liora::components::{Button, Popover};

let popup = Popover::new(Button::new("Actions"))
    .flush_content()
    .content(|_window, _cx| {
        // Your menu/panel root controls min width, padding, scrolling, and item spacing.
        liora::components::Space::new()
            .padding_md()
            .child(Button::new("Archive"))
            .child(Button::new("Delete").danger())
    });

let roomy_popup = Popover::new(Button::new("Details"))
    .content_padding(gpui::px(20.0))
    .content(|_window, _cx| "Padded plain content");
```

`Dropdown`, `DropdownButton`, `Menu` submenus, and `Popconfirm` already use this flush mode internally, so their menus and confirmation panels keep consistent dimensions across placements.

Dropdown rows use native Menu/MenuItem semantics: `Dropdown::disabled_item(label)` creates a non-executable disabled row, and enabled rows support focus-aware Arrow/Home/End navigation and complete pointer or Enter/Space activation. Tab/Shift+Tab closes the menu and moves focus through the host’s normal tab order. Long-menu scrolling/revealing is not implied.

### Keep app state in app views

Do not put product data models in `liora-components`. Store app state in your GPUI view/entity and pass only display values/callbacks to components:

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

## Internationalization and locales

Docs has a dedicated `Locales` page with the full application-level guide, including codegen, runtime switching, fallback behavior, and custom translators. The README version below is the quick integration path.

Liora's locale system is deliberately low-coupling: language resources live in external TOML files, Rust code uses typed keys such as `locales::empty::description`, and the runtime translator can be replaced by the application.

Docs resolves theme choices and its About/Updates heading, explanation and actions from existing typed locale keys at render time. The theme selector retains its entity, selected value and callback when the language changes; authored documentation stays in its source language.

Both `Config::set_locales_config` and the free `set_locales_config` function advance the currently stored locale version with saturation at `u64::MAX`; the replacement config's version is ignored.

Directory loading is all-or-nothing: `LocalesMap::load_dir` and runtime `load_locales_dir` preserve existing translations when any file cannot be read or parsed. A failed runtime load also preserves the locale version and remembered resource directory; repair the file before retrying. Successful loads still replace each loaded locale while retaining locales absent from the directory.

Use this feature when you need:

- `assets/locales/<locale>.toml` files outside Rust source code;
- generated `locales::section::key` constants instead of hardcoded strings like `"empty.description"`;
- runtime language switching with `apply_locale(window, cx, locale)`;
- a fallback locale plus Liora's small built-in fallback resources;
- an escape hatch for a custom translation backend through `Translator`.

### 1. Add language files

Create one TOML file per locale. Nested TOML tables become dot-separated keys internally, while Rust call sites use generated modules.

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

Keep the same key set in every locale file whenever possible. Missing keys fall back to the configured fallback locale, then Liora's built-in core resources, then the key path itself.

### 2. Generate typed keys for the current package

For an app inside the Liora workspace, include the shared generator from `liora-core` and use the workspace `toml` dependency:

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

For an external app using crates.io, vendor the small `locales_codegen.rs` helper into `build-support/` and point it at the public `liora::Locales` type:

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

Then include the generated module from your app:

```rust
pub mod locales {
    include!(concat!(env!("OUT_DIR"), "/locales_keys.rs"));
}
```

By default the generator scans the current package's `./assets/locales` directory and emits constants like:

```rust
locales::common::ok
locales::empty::description
locales::docs::subtitle
```

If your resources live elsewhere, configure paths in `Cargo.toml`. Relative paths are resolved from the package root.

```toml
[package.metadata.liora.locales]
paths = ["assets/locales", "../shared/locales"]
```

### 3. Load resources during app initialization

```rust
use liora::{Options, init_liora_with_options};

fn setup(cx: &mut gpui::App) {
    let options = Options::system()
        .with_locale("en-US")
        .with_fallback_locale("zh-CN")
        .try_with_locales_dir("assets/locales")
        .unwrap_or_else(|_| Options::system().with_locale("en-US"));

    init_liora_with_options(cx, options);
}
```

Gallery and Docs use `env!("CARGO_MANIFEST_DIR")` to build an absolute path for packaged applications:

```rust
fn app_locales_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/locales")
}
```

### 4. Use keys in UI code

For Liora text-oriented component builders, pass the typed key directly. The component resolves it during render, so runtime language switching updates the UI after a window refresh.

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

When you need an immediate `SharedString` for APIs that do not accept `LocalizedText` yet, call `tr(cx, key)` explicitly:

```rust
use liora::{locales, tr};

fn window_title(cx: &gpui::App) -> gpui::SharedString {
    tr(cx, locales::common::loading)
}
```

### 5. Switch language at runtime

```rust
use liora::apply_locale;

fn switch_to_chinese(window: &mut gpui::Window, cx: &mut gpui::App) {
    if let Err(error) = apply_locale(window, cx, "zh-CN") {
        eprintln!("failed to switch locale: {error}");
    }
}
```

If the target locale is not already loaded, use `switch_locale_from_dir(window, cx, locale, dir)` to load it from disk and switch in one operation.

### 6. Replace the translator when needed

Applications with an existing localization stack can implement `Translator` and inject it with `Options::with_translator(...)`, `set_translator(...)`, or `set_shared_translator(...)`. Liora components depend only on typed `Locales` keys; the backend still receives the string path so your app can map it to a database, remote service, ICU/Fluent layer, or any other system.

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

### Rules of thumb

- Do not hardcode translation paths at call sites; prefer `locales::section::key`.
- Use direct keys for component builders, and `tr(cx, key)` only when an immediate string is required.
- Keep language files external to Rust source code.
- Keep all app shell text in TOML; Docs markdown page bodies can remain single-language unless your product requires translated markdown content.
- Re-run `cargo check` after editing TOML so build scripts regenerate the typed keys.
- For standalone raw executables, embed a baseline `LocalesMap` with `include_str!("../assets/locales/<locale>.toml")`, then let `try_with_locales_dir(...)` override it when installer/portable resources are present. This prevents downloaded single-file binaries from displaying raw keys such as `language.label`.

## Component catalog

| Category | Components |
|---|---|
| Basic and layout | `Button`, `ButtonGroup`, `Icon`, `Link`, `Text`, `Title`, `Paragraph`, `SelectableTextGroup`, `Space`, `Grid`, `GridItem`, `Divider`, `Row`, `Col`, `Container`, `Shell`, `Sidebar`, `TitleBar`, `Flex`, `Scrollbar`, `ScrollableMask`, `Splitter`, `DockLayout`, `Affix`, `Backtop` |
| Form controls | `Input`, `InputNumber`, `Textarea`, `Checkbox`, `CheckboxGroup`, `TodoItem`, `TodoList`, `Radio`, `RadioGroup`, `Switch`, `Select`, `Slider`, `Form`, `FormItem`, `Rate`, `DatePicker`, `TimePicker`, `DateTimePicker`, `Upload`, `Cascader`, `Transfer`, `ColorPicker`, `Autocomplete`, `InputTag`, `Mention`, `TreeSelect`, `SearchableList`, `OtpInput` |
| Feedback and overlays | `Alert`, `Tooltip`, `Popover`, `Popconfirm`, `Dialog`, `Drawer`, `Message`, `Notification`, `MessageBox`, `Loading`, `Dropdown`, `DropdownButton`, `Preview`, `Tour`, `HoverCard`, `FocusTrap` |
| Navigation | `NavigationMenu`, `Tabs`, `Breadcrumb`, `Steps`, `PageHeader`, `Anchor`, `Accordion` |
| Data display | `Table`, `List`, `VirtualizedTable`, `VirtualizedTree`, `VirtualizedList`, `Progress`, `Skeleton`, `Empty`, `Result`, `Descriptions`, `Timeline`, `Tree`, `Pagination`, `Statistic`, `Segmented`, `Tag`, `Avatar`, `Badge`, `Calendar`, `Carousel`, `Image`, `Watermark`, `HighlightedText`, `Kbd`, `GroupBox`, `StatusBar`, `SettingsPage`, `SettingsGroup`, `SettingsItem` |
| Charts and metrics | `LineChart`, `AreaChart`, `BarChart`, `PieChart`, `RingChart`, `Sparkline`, `SignalMeter`, `HeatBar`, `SegmentRatioBar`, `CandlestickChart` |
| Editing and utility | `CodeBlock`, `CodeEditor`, `CopyButton`, `QrCode`, `Timer`, `Label`, `Operation`, `Clipboard`, draggable list helpers |
| App shell and platform | `Shell`, `AppWindowFrame`, `TitleBar`, `Sidebar`, `WindowFrameMode`, `StatusBar`, `DockLayout`, `Menu` / `MenuBar`, `liora-tray`, Linux desktop identity helpers, package metadata helpers, updater helpers |

`TodoList` supports display-only filtering and sorting plus contextual header, empty-state, and footer renderers. `TodoItem` toggles on primary press; trailing actions are independent of completion. See the [TodoList guide](apps/liora-docs/content/pages/todo.md) and the [interactive Clipboard example](apps/liora-docs/content/pages/clipboard.md).

`HighlightedText` renders native selectable search results using Unicode character indices supplied by the host; it does not perform search. See the [HighlightedText guide](apps/liora-docs/content/pages/highlighted_text.md).

### Component consolidation notes

Liora avoids duplicate controls for the same job:

- Use `Drawer` for both full drawers and lightweight sheet-style panels. `Drawer::sheet()` provides the compact defaults that would otherwise become a separate Sheet control.
- `Drawer::close(cx)` dismisses only the topmost drawer; use `Drawer::close_id(id, cx)` to dismiss a specific drawer without closing others.
- Drawer Escape handling also works while focus remains on the opening control. Only the topmost drawer's policy applies, including when focus stays in an underlying drawer; `close_on_escape(false)` preserves the stack. Opening does not move focus or introduce a focus trap, and `show` installs its keyboard binding even after core-only initialization.
- Use `Select` for fixed options and searchable selection. `Select::searchable(...)`, `.multiple()`, item groups, disabled items, and footer slots cover Combobox-style workflows.
- Use `Switch` for settings booleans and `Segmented` / button-style selections for toolbar or view-mode choices; the former standalone Toggle control was removed to avoid API duplication.
- `Checkbox` and `Switch` retain their native root identity, expose checked/disabled semantics, and support Tab/Shift+Tab plus Enter/Space. Give every `Switch` and textless `Checkbox` a meaningful `aria_label`; a Checkbox's visible `label` is its default name. `set_disabled` preserves the entity while removing disabled controls from the Tab order. Native assistive-technology state mapping remains platform-adapter-dependent.
- Use `Text` for both inline text and lightweight app documents. `Text::document(...)`, `TextBlock`, and `Text::markdown(...)` cover TextView-style About/Help/Release notes content. `Text`, `Title`, and `Paragraph` are mouse-selectable by default; call `.selectable(false)` only for decorative labels or non-copyable chrome. Use `SelectableTextGroup` when selection must continue across multiple `Text`, `Title`, and `Paragraph` blocks without flattening their native typography.
- `Text` and `Paragraph` expose current content as a native Label value; `Title` exposes a named Heading at levels 1–6. `.selectable(false)` preserves these semantics. Native export adds no duplicate glyph text or Tab stops. Check Linux heading levels and screen-reader behavior separately on the target platform.

## Native packaging

Repository-owned packaging readiness is implemented through the published `liora-packager` library plus the repository-local `xtask` command wrapper:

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


Font variants:

| Variant | Raw executable | Installers / portable archives | Use when |
|---|---|---|---|
| `without-fonts` | Normal release build, no app font bytes embedded | Does not include app `assets/fonts` | Default/smaller download; uses system fonts or user-provided external font paths |
| `with-fonts` | Builds app with `--features embedded-fonts` | Includes app `assets/fonts` as external resources | You want bundled MiSans resources/fallback for Gallery/Docs typography |

`--font-variant` defaults to `without-fonts`. For packaging, `--font-variant all` builds and packages both variants in sequence and writes one combined manifest, checksum list, and set of notes under `target/packages`. CI publishes both variants and names release assets with `-without-fonts` or `-with-fonts` suffixes.

On macOS with `--format app`, `install-smoke --dry-run` only writes and prints the manual `.app` plan; it does not run the commands, install the app system-wide, or sign it. The plan uses the product-name bundle, copies it to a unique temporary directory, checks `Contents/MacOS/<binary>` there as a regular executable file, then opens that exact bundle with `open -W -n` (which waits until the user closes the app) before cleaning up only the temporary copy. `.app` is not supported by `--execute-install`.

Build and package each font variant together: `--skip-build` reuses the current release executable, not a variant-specific binary cache. Root `target/packages/` manifest/checksum/release-note summaries retain matching, existing sibling app/platform/font-variant artifacts and replace only selected directories. Retained records keep their original build provenance and expected signing state; corrupt metadata or changed retained bytes fail packaging rather than being silently accepted. These summaries are a local inventory, not independent signature verification or a single-release certification.

Real generation validates retained sibling records before invalidating prior summaries, then leaves summaries absent if generation or summary writing fails; dry runs preserve existing output. The standalone macOS bundle checker is not an automatic workflow gate: only with separate native-execution authorization, use `python3 -m scripts.verify_macos_app target/packages/package-manifest.json target/packages/liora-gallery/macos/without-fonts` (or select `with-fonts`). It consumes the published `sha256-app-bundle-v1` integrity contract and directly runs only the selected bundle; this is not signing/notarization or cross-platform acceptance.

Supported release artifacts include:

| Platform | Raw apps | Gallery installers/packages |
|---|---|---|
| Linux x64 | `liora-docs`, `liora-gallery` | AppImage, `.deb`, `.rpm`, portable `.tar.gz` |
| macOS arm64 | `liora-docs`, `liora-gallery` | `.dmg` |
| Windows x64 | `liora-docs.exe`, `liora-gallery.exe` | NSIS setup `.exe`, MSI |

GitHub Release asset selection skips `.app` directories case-insensitively, so bundle contents cannot overwrite sibling downloads or duplicate their asset-index entries. Raw executables and supported Gallery package downloads remain included for both font variants; portable staging internals remain excluded.

### RPM release signing setup

Generate a dedicated publisher key **once on a trusted owner machine**, not on an installer's machine or on every CI run. Install GnuPG 2.4+ and GitHub CLI (`gh`); you need permission to manage the target repository's Actions secrets and variables. Run the following steps in the **same dedicated Bash session** and replace the example email with a release contact you control.

**1. Generate/export an RSA-4096 signing key (OpenPGP v4, expires in two years):**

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

This creates an **unencrypted** private key because the native RPM backend cannot accept a key passphrase. The private directory is outside the checkout; never commit it, print the private key, attach it to a release, or reuse your personal GPG key. Stop if the 40-digit check fails; never truncate a longer fingerprint.

**2. Inspect the displayed public-key fingerprint, then configure repository Actions settings:**

| GitHub Actions setting | Value |
| --- | --- |
| Repository **Secret** `LIORA_RPM_SIGNING_PRIVATE_KEY` | Entire contents of `rpm-signing-key.asc`, including `BEGIN/END PGP PRIVATE KEY BLOCK`; not a file path or public key |
| Repository **Variable** `LIORA_RPM_SIGNING_FINGERPRINT` | Full 40-hex-digit **primary-key** fingerprint; public, not a short key ID or a separately generated random value |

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

Without `gh`, use **Settings → Secrets and variables → Actions → Secrets → New repository secret**, and the **Variables → New repository variable** tab for the fingerprint. The current workflow reads repository-level settings: environment-only values will not work unless its job is explicitly bound to that environment. Secret values cannot be read back; `gh secret list` shows names, while `gh variable get` lets you compare the stored fingerprint.

**3. Publish trust and keep backups:** publish the complete fingerprint and public key through an owner-controlled channel with credentials independent of GitHub, such as your release website. The key/fingerprint attached to the same GitHub Release are not an independent trust anchor. Store the private export and `$GNUPGHOME/openpgp-revocs.d/` revocation certificate in an encrypted offline backup before removing the working copy. Protect release tags/workflow write access. Reuse this identity between releases; renew before expiry and re-export/update the secret and public key, or deliberately rotate both settings and announce the new fingerprint independently. See the [full signing policy](packaging/signing-policy.md#rpm-build-and-release-signing) for local builds, renewal, rotation, and CI verification.

For installation, independently verify the fingerprint, run `sudo rpm --import RPM-GPG-KEY-liora`, then require `rpmkeys --define '_pkgverify_level all' --checksig ./package.rpm` to succeed. Install/update with `sudo dnf --setopt=localpkg_gpgcheck=1 install ./package.rpm` on Fedora/RHEL or `sudo zypper install ./package.rpm` on openSUSE/SLES. The updater never imports trust or re-signs downloads. Fedora's `rpm-setup-autosign` only configures local `rpmbuild`; v0.5.0 assets remain unchanged.

Packaging rules:

- keep apps pure Rust + GPUI native;
- keep app icons and tray/status icons in app-owned asset folders;
- use `liora-packager`/`xtask` for package metadata instead of adding a web runtime;
- Windows app build scripts should embed icon/file metadata only; GPUI's Windows backend already provides the application manifest.

## Troubleshooting

### Cargo resolves two copies of GPUI

Compare the source URLs and revisions in `Cargo.lock`. For a registry SDK using GPUI `=0.3.0`, add this patch to the application workspace root.

```toml
[patch.crates-io]
gpui = { git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a" }
```

Verify with:

```bash
cargo tree -i gpui
cargo tree -p gpui
```

### `use of unresolved crate gpui` or `gpui_platform`

Add direct dependencies when your final binary names GPUI types or starts the app runtime:

```toml
[dependencies]
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
# Enable native image decoding when default features are disabled.
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["image"] }
```

### Linux build fails because GTK, Wayland, X11, Vulkan, ALSA, or font packages are missing

Install native build dependencies. On Fedora-like systems, inspect and adapt:

```bash
scripts/install-fedora-deps.sh
```

On Debian/Ubuntu-like systems, install the equivalent `libgtk-3-dev`, Wayland/X11/xkbcommon, fontconfig/freetype, Vulkan, ALSA, and `pkg-config` packages.

### Icons render in titlebar but not in the Linux taskbar

On Wayland, register a desktop identity and set `WindowOptions.app_id` to the same name. The compositor resolves taskbar icons from `.desktop` metadata and the icon theme.

```rust
WindowOptions {
    app_id: Some("acme-notes".into()),
    ..Default::default()
}
```

### Dark/System theme flashes on startup

Create windows with `show: false`, call `attach_system_theme_observer(window, cx)` at the beginning of the `open_window` callback, and activate the window after the `open_window` task resolves.

On Linux and FreeBSD, GPUI exposes the window appearance without a separate readiness flag. When the app starts with Light, Liora consults desktop hints before opening a window. Once attached, it uses the window snapshot, including Light while the desktop portal response is pending. A stale GTK hint can override an early Light result. Changes between the first read and subscription can be missed. Attach the observer to each window and use a fixed mode if your application requires a specific first-frame theme.

GTK settings resolve `gtk-theme-name` and `gtk-application-prefer-dark-theme` independently of line order. A `true` preference requests the dark variant; `false` does not override an explicitly dark theme name with light. Without a recognized theme name, explicit `false` retains the light startup fallback.

### Input text or focus state resets during render

Store stateful controls in `gpui::Entity<T>` fields rather than constructing them inside every render pass.

```rust
struct ViewState {
    input: gpui::Entity<liora::components::Input>,
}
```

### Toast macros panic because `MessageManager` is missing

Use `liora::init_liora(cx)` or `liora_components::init_liora(cx)`. If you intentionally use only `liora_core`, initialize component services yourself before calling toast helpers.

### Windows link fails with duplicate `MANIFEST` resource

Do not embed your own Windows Common Controls manifest in app `build.rs` when using GPUI's Windows backend. Embed icons and file metadata only; `gpui_platform` enables GPUI's `windows-manifest` feature for Windows.

### Release package contains too many files

Only upload distributable raw binaries, installers/packages, and `SHA256SUMS.txt`. Keep generated notes/config files in the release body or CI artifacts, not as end-user release assets.

### Which docs should I read next?

- `apps/liora-docs/content/pages/quick_start.md` for adoption setup.
- `apps/liora-docs/content/pages/theme_system.md` for startup theme/window behavior.
- `apps/liora-docs/content/pages/packaging_workflow.md` for release packaging.
- `apps/liora-gallery/src/demos/` for component-by-component usage.

## Quality gates

Repository contributor checks, CI, native packaging, and SDK releases use Rust 1.100.1. `rust-toolchain.toml` selects that version and `rustfmt` automatically through rustup; keep the workflow action pins in sync when updating it. This contributor pin does not change the downstream Rust requirement above.

Before publishing or submitting changes, run:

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

For release builds:

```bash
cargo build --workspace --release
cargo run --release -p xtask -- package validate
cargo run --release -p xtask -- package release-readiness
```

## Design principles

- **Native first**: all components render through GPUI element trees, native text, native input, and native paint paths.
- **Application-ready defaults**: theme, overlay, message, keyboard, and selection behavior work from one setup call.
- **Composable over prescriptive**: components expose builder-style APIs; product data and screen composition stay in applications.
- **Token-driven visuals**: light/dark/system themes use semantic tokens for surfaces, text, borders, masks, and interaction states.
- **Performance-aware data UI**: charts and virtualized views include downsampling, hit testing, cache limits, and visible-area rendering patterns.

## Runtime model

`liora::init_liora(cx)` is the recommended application entry point when using the facade crate. It initializes Liora core/theme state, global component services, and key bindings for interactive controls.

Use `liora::init_liora_with_mode(cx, ThemeMode::Light | ThemeMode::Dark | ThemeMode::System)` when the product needs to choose an explicit startup theme mode. Runtime theme switches use `apply_theme_mode(window, cx, mode)` from `liora_core` or the facade's `core` module.

Typography defaults are system-native: Liora does not load branded fonts by default and does not map the whole UI to Zed-specific font aliases. Custom fonts are opt-in via ordered `FontConfig` fallback lists, `Options`, `load_app_fonts`, `load_fonts_from_dir`, `load_font_assets`, `load_embedded_fonts`, the low-level `load_custom_fonts`, and `set_font_config`.

Stateful controls such as `Input`, `Switch`, `Select`, `TreeSelect`, `CodeEditor`, and virtualized views should live in `gpui::Entity<T>` fields so focus, open state, selections, scroll state, and text values survive re-rendering. `CodeEditor` v2 owns its own buffer/selection/viewport state and uses visible-row rendering; keep it as an entity rather than rebuilding it inline.

## Technical differentiators

Liora is more than a component catalog:

- **One-dependency adoption**: the crates.io `liora` facade re-exports the maintained public SDK modules so app manifests stay compact while focused utility crates remain independently usable.
- **One-call application setup**: `init_liora(cx)` centralizes core configuration, component services, and keyboard bindings so applications do not repeat per-widget setup.
- **Native Markdown documentation**: Markdown stays as authored content, while the running Docs app renders it into Liora/GPUI nodes and verifies external Rust snippets.
- **Native charts without a browser layer**: chart primitives use Rust data structures, GPUI paint paths, hit testing, and downsampling instead of a WebView chart runtime.
- **Application-shell coverage**: tray residency, toasts, theme switching, searchable component navigation, and real layout patterns are exercised in native apps.
- **Packaging-aware from the workspace**: installer information, manifests, checksums, backend configs, and dry-run install plans are validated alongside code.

## Documentation maintenance rule

Every future code change must ask: **does README need to change?**

Update `README.md` and `README.zh-CN.md` in the same change when you modify:

- public crate names, features, or dependency instructions;
- GPUI revision, patch strategy, or platform feature flags;
- initialization APIs, theme behavior, fonts, icons, window startup, or tray behavior;
- component names, major component APIs, examples, or app-shell patterns;
- packaging, updater, release assets, CI commands, MSRV, or troubleshooting guidance.

If README does not need a change, state that explicitly in the final change summary.

## Contributing

Read `CONTRIBUTING.md` before opening a pull request. Important boundaries:

- keep Liora pure Rust + GPUI native;
- do not introduce Tauri, WebView, HTML/CSS/DOM, browser runtime, or web chart shells;
- do not put product data models or page-only helpers into `liora-components`;
- keep Gallery, Docs, snippets, tests, and both READMEs in sync with public behavior.

### Hover previews and watermark transforms

`HoverCard` opens on pointer hover. `Watermark` paints rotated/skewed text natively:

```rust
Watermark::new(content, "CONFIDENTIAL")
    .rotate(-32.0)
    .skew(16.0, 0.0)
    .rotation_center(0.0, 0.5); // normalized tile-local origin
```

## License

Copyright 2026 Liora Contributors. Liora’s own code is licensed under the [Apache License 2.0](LICENSE.md). Commercial use and integration into closed-source applications are permitted. When redistributing, include the license, mark modified files and retain applicable notices. Third-party code, fonts and icons retain their own terms. For earlier releases, check the terms supplied with that version.

For WinGet, use `Liora.Gallery` and only the official Windows `without-fonts` installers starting with v0.7.0. Do not list v0.6.1 or earlier releases: their original terms still apply.

### Hover previews and watermark transforms

`HoverCard` opens on pointer hover. `Watermark` paints rotated/skewed text natively:

```rust
Watermark::new(content, "CONFIDENTIAL")
    .rotate(-32.0)
    .skew(16.0, 0.0)
    .rotation_center(0.0, 0.5); // normalized tile-local origin
```
