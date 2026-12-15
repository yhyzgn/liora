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

## App bundle integrity

The collector treats each `.app` directory (case-insensitively) as one artifact and never discovers its children as separate packages, even when App is not requested. A regular file named `.app` is invalid. App integrity uses `checksum.algorithm = "sha256-app-bundle-v1"`; ordinary package files retain `"sha256"`. The JSON shape is unchanged. Consumers must dispatch on the algorithm, not assume every digest is a file checksum. Bundle digests appear in JSON and release notes, **not** the SHA256SUMS-compatible `checksums.txt` file.

`sha256_app_bundle` is supported on Unix (including macOS and Linux); other hosts return `Unsupported`, never a file-hash fallback. The v1 digest is SHA-256 of this precisely ordered byte stream:

1. The ASCII bytes `liora-app-bundle-v1` followed by one NUL byte.
2. A record for the root directory, then depth-first pre-order records for its descendants. Each directory's immediate children are sorted lexicographically by raw Unix filename bytes. Hidden entries and empty directories are included; symlinks are recorded, never descended.
3. Each record starts with one ASCII type byte: `d` (directory), `f` (regular file), or `l` (symlink). Next comes the relative path as raw Unix bytes, preceded by its byte length as an unsigned 64-bit big-endian integer. The root path is empty; descendant paths use `/` separators and exclude the bundle's own name.
4. Directory and file records next contain `mode & 07777` as an unsigned 32-bit big-endian integer. A file record then contains exactly 64 lowercase ASCII hexadecimal bytes of its ordinary file SHA-256. A symlink record instead contains the literal link target as raw Unix bytes preceded by an unsigned 64-bit big-endian byte length; symlink permissions are excluded.

Relative framework links such as `Versions/Current -> A` are supported. Absolute, unresolved, cyclic and out-of-bundle links and special filesystem nodes are rejected. The bundle root must be a real directory, not a symlink. Hash only immutable package outputs: this is not a concurrent-filesystem snapshot. Renaming or moving an unchanged bundle preserves its digest; changing paths, contents, file/directory permissions, empty directories or literal link targets changes it. Ownership, timestamps, hard-link identity, xattrs (including quarantine), ACLs and symlink permissions are not represented. This is **non-signature integrity only**, not Apple code signing, notarization, Gatekeeper or native launch acceptance. Any future encoding change requires a new algorithm name; no unversioned bundle hash is accepted.

The implementation relies on Rust's documented [non-following metadata](https://doc.rust-lang.org/std/fs/fn.symlink_metadata.html), [literal link target](https://doc.rust-lang.org/std/fs/fn.read_link.html), [Unix filename bytes](https://doc.rust-lang.org/std/os/unix/ffi/trait.OsStrExt.html) and [Unix mode](https://doc.rust-lang.org/std/os/unix/fs/trait.MetadataExt.html#tymethod.mode) APIs, reusing this crate's existing SHA-256 implementation without additional dependencies.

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

Liora code is licensed under the [Apache License 2.0](https://github.com/yhyzgn/liora/blob/main/LICENSE.md). Third-party code and assets retain their own licenses.

