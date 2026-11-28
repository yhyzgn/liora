# Liora Packager

Packaging metadata and artifact helpers for native GPUI applications.

## What it provides

This crate backs Liora's xtask packaging flow and release artifact validation. It models app metadata, cargo-packager configuration, checksums, package manifests, and layout validation.

Layout validation requires the existing packaging directories and readable regular files for app configuration, desktop metadata, icons and Windows resources. Missing paths produce `MissingPath`; wrong kinds, read errors and invalid text produce `InvalidAsset`. The shared macOS entitlements file is checked only for plist/dictionary markers, not XML or entitlement-schema correctness. App font directories and generated icon bundles remain optional.

## Quick example

```rust
use liora_packager::validate_packaging_layout;

let report = validate_packaging_layout(std::env::current_dir().unwrap());
assert!(report.is_ok(), "{report}");
```

## Recommended usage

- Prefer the top-level `liora` crate for ordinary applications.
- Depend on `liora-packager` directly when you need fine-grained dependency control or are building another Liora crate.
- Keep application UI pure Rust + native GPUI; Liora crates do not require WebView, Tauri, HTML, CSS, or DOM runtime paths.

## GPUI dependency note

Liora uses the repository-maintained GPUI derivative described in [the source maintenance boundary](../../third_party/gpui/README.md), based on official `zed-industries/zed`. Follow the root README for the exact immutable Liora Git revision and application-root patch. Do not mix it with official GPUI or other forks; SDK manifests must not contain developer-local paths.

## Documentation

- Repository: <https://github.com/yhyzgn/liora>
- Main README: <https://github.com/yhyzgn/liora#readme>
- Chinese README: <https://github.com/yhyzgn/liora/blob/main/README.zh-CN.md>

## License

This crate uses the repository license declared in `LICENSE.md`.

