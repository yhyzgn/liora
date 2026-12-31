# Liora Icons Optimizer

Build-time optimizer for Liora icon bundles.

## What it provides

Add this crate as a build dependency in applications that use bundled `IconName` enums. It scans Rust/content sources, copies the referenced SVG files into the app icon bundle, and produces a report for packaging diagnostics.
An explicit `IconName::all()` request intentionally includes the full icon pack.

## Quick example

```rust
fn main() {
    liora_icons_optimizer::Optimizer::new()
        .scan_dir("src")
        .bundle_auto()
        .run();
}
```

## Recommended usage

- Prefer the top-level `liora` crate for ordinary applications.
- Depend on `liora-icons-optimizer` directly when you need fine-grained dependency control or are building another Liora crate.
- Keep application UI pure Rust + native GPUI; Liora crates do not require WebView, Tauri, HTML, CSS, or DOM runtime paths.

## GPUI dependency note

Use the same official `zed-industries/gpui` revision for `gpui` and `gpui_platform` as the [workspace manifest](../../Cargo.toml). When consuming a published SDK that uses the `=0.3.0` registry fallback, apply the [host manifest instructions](../../README.md#gpui-dependency-and-local-patch-policy) to keep one GPUI type identity.

## Documentation

- Repository: <https://github.com/yhyzgn/liora>
- Main README: <https://github.com/yhyzgn/liora#readme>
- Chinese README: <https://github.com/yhyzgn/liora/blob/main/README.zh-CN.md>

## License

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.

