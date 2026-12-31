# Adoption Guide

This page is for a Rust/GPUI project that wants to adopt Liora without treating sample apps as separate products.

## 10-minute path

1. Install Rust stable and the GPUI platform dependencies from Quick Start.
2. Run the maintained native surfaces:

```bash
cargo run -p liora-gallery
cargo run -p liora-docs
```

3. Use Gallery to inspect component behavior and app-shell interactions such as menu search, theme switching, tray controls, toasts, and close-to-tray flow.
4. Use Docs to copy the setup shape: `liora::init_liora(cx)` as the one-line default entry point. It initializes core/theme state, global component services, and component key bindings. Use `liora::init_liora_with_mode(cx, ThemeMode::Light | ThemeMode::Dark | ThemeMode::System)` when a product wants an explicit startup mode.
5. Keep stateful controls as `Entity<T>` fields in your own app views.

## Canonical app surfaces

Liora no longer maintains separate `minimal-app` or `dashboard-app` binaries. That functionality belongs in the maintained native apps:

- Gallery is the visual dogfooding surface for components, filters, theme switching, feedback, tray residency, and shell-level interactions.
- Docs is the adoption/reference surface for setup, architecture, packaging, and component usage.

This avoids sample-only drift. If Gallery or Docs needs raw GPUI glue for a common product behavior, treat that as a signal to improve Liora components or shell helpers instead of creating another standalone sample app.

## Minimal app shape

A downstream application still follows the same minimal setup:

```rust
use gpui::App;
use liora::init_liora;

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        init_liora(cx);
        // open your product window here
    });
}
```

## Dependency shape

Use a sibling checkout of the migrated Liora source. The published Liora 0.7.0 SDK uses GPUI 0.2.2 and requires its original pin. This checkout uses the [official GPUI repository](https://github.com/zed-industries/gpui) at the same revision for both GPUI crates. Add the target features from Quick Start for your platform. macOS requires SDK 26 and runtime 12+.

```toml
[dependencies]
liora = { path = "../liora/crates/liora" }
gpui = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false }
# Enable native image decoding when default features are disabled.
gpui_platform = { version = "=0.3.0", git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a", default-features = false, features = ["image"] }
```

For a future SDK publication that declares GPUI `=0.3.0`, Cargo normalizes the SDK dependency to the registry. Only those registry hosts need this additional section at the application workspace root. The Git revision includes the optional image decoder feature absent from the registry snapshot.

```toml
[patch.crates-io]
gpui = { git = "https://github.com/zed-industries/gpui", rev = "17109f07a5a7f75b484de73404341b40497c957a" }
```

## Opt-in WebView

For host-owned web content add `liora-webview = { path = "../liora/crates/liora-webview" }` explicitly. Gallery, Docs and the facade leave it out. See the [crate README](https://github.com/yhyzgn/liora/blob/main/crates/liora-webview/README.md) for lifetime, navigation, messaging and platform limits. Linux requires X11/XWayland, GTK3 and WebKitGTK 4.1. macOS and Windows runtime behavior remains unverified.

## Component adoption checklist

Before using a component in production, check:

- Docs page for effect + code examples.
- Gallery page for native visual behavior.
- Whether it has state that should live in an `Entity<T>`; app-level key bindings are covered by `liora::init_liora(cx)`.
- Whether it should live as `Entity<T>` instead of being rebuilt every render.
- Overlay close policy: ESC and outside-click behavior for popups, drawers, dialogs, Preview, and Tour.
- Performance knobs for large data components such as CodeBlock, charts, and virtualized controls.

## Packaging downstream apps

Liora's own Gallery and Docs apps use the published `liora-packager` library through the repository-local `xtask` wrapper. A downstream product can reuse `liora-packager` APIs or copy the wrapper structure if it wants native installers, but component-library users do not need to publish Liora's raw binaries.

The package release gate is:

```bash
cargo run -p xtask -- package release-readiness
```

Formal releases remain owner-controlled because macOS notarization, Windows signing, and destructive system-level installer smoke tests require protected credentials or dedicated runners.
