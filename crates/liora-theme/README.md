# Liora Theme

Design tokens and semantic theme data for native GPUI components.

## What it provides

This crate contains the theme primitives consumed by `liora-core`, `liora-components`, and application code that needs stable semantic colors, radii, shadows, and interaction states.

## Quick example

```rust
use liora_theme::Theme;

let light = Theme::light();
let dark = Theme::dark();
assert_ne!(light.neutral.body, dark.neutral.body);
```

## Recommended usage

- Prefer the top-level `liora` crate for ordinary applications.
- Depend on `liora-theme` directly when you need fine-grained dependency control or are building another Liora crate.
- Use `filled_foreground(background)` for black or white content on a known opaque semantic fill. It maximizes WCAG contrast; preserve explicit foregrounds and resolve compositing or gradients separately.
- Keep application UI pure Rust + native GPUI; Liora crates do not require WebView, Tauri, HTML, CSS, or DOM runtime paths.

## GPUI dependency note

Use the same official `zed-industries/gpui` revision for `gpui` and `gpui_platform` as the [workspace manifest](../../Cargo.toml). When consuming a published SDK that uses the `=0.3.0` registry fallback, apply the [host manifest instructions](../../README.md#gpui-dependency-and-local-patch-policy) to keep one GPUI type identity.

## Documentation

- Repository: <https://github.com/yhyzgn/liora>
- Main README: <https://github.com/yhyzgn/liora#readme>
- Chinese README: <https://github.com/yhyzgn/liora/blob/main/README.zh-CN.md>

## License

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.

