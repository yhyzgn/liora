# Liora Icons

Native GPUI icon primitive and shared icon asset loader.

## What it provides

This crate renders SVG icon paths through GPUI assets and provides the `IntoIconPath` trait used by bundled icon-pack crates. It also supports inline SVG strings and caller-owned SVG files.

## Quick example

```rust
use liora_icons::{Icon, IconAssetSource};

fn main() {
    gpui_platform::application()
        .with_assets(IconAssetSource)
        .run(|_cx| {
            let _icon = Icon::new("assets/icons/product.svg").size_lg();
        });
}
```

## Recommended usage

- Prefer the top-level `liora` crate for ordinary applications.
- Depend on `liora-icons` directly when you need fine-grained dependency control or are building another Liora crate.
- Keep application UI pure Rust + native GPUI; Liora crates do not require WebView, Tauri, HTML, CSS, or DOM runtime paths.

## GPUI dependency note

Use the same official `zed-industries/gpui` revision for `gpui` and `gpui_platform` as the [workspace manifest](../../Cargo.toml). When consuming a published SDK that uses the `=0.3.0` registry fallback, apply the [host manifest instructions](../../README.md#gpui-dependency-and-local-patch-policy) to keep one GPUI type identity.

## Documentation

- Repository: <https://github.com/yhyzgn/liora>
- Main README: <https://github.com/yhyzgn/liora#readme>
- Chinese README: <https://github.com/yhyzgn/liora/blob/main/README.zh-CN.md>

## License

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.

