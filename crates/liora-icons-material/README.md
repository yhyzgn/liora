# Liora Material Design Icons

Bundled Google Material Design SVG icon paths for Liora.

## What it provides

This crate exposes a typed `IconName` enum for the Google Material Design icon pack. Icons render through `liora-icons::Icon` and GPUI's asset system. Application build scripts can use `liora-icons-optimizer` to package only the icons actually used.

## Quick example

```rust
use liora_icons::Icon;
use liora_icons_material::IconName;

let icon_name = IconName::SearchOutlined;
let _icon = Icon::new(icon_name);
```

## Recommended usage

- Prefer the top-level `liora` crate for ordinary applications.
- Depend on `liora-icons-material` directly when you need fine-grained dependency control or are building another Liora crate.
- Keep application UI pure Rust + native GPUI; Liora crates do not require WebView, Tauri, HTML, CSS, or DOM runtime paths.

## GPUI dependency note

Liora uses the repository-maintained GPUI derivative described in [the source maintenance boundary](../../third_party/gpui/README.md), based on official `zed-industries/zed`. Follow the root README for the exact immutable Liora Git revision and application-root patch. Do not mix it with official GPUI or other forks; SDK manifests must not contain developer-local paths.

## Documentation

- Repository: <https://github.com/yhyzgn/liora>
- Main README: <https://github.com/yhyzgn/liora#readme>
- Chinese README: <https://github.com/yhyzgn/liora/blob/main/README.zh-CN.md>

## License

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.

