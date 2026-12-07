# Liora Packaging Resources

This directory contains static resources consumed by `cargo xtask package` and
`crates/liora-packager`.

The Gallery and Docs packages remain pure Rust + GPUI native applications. These static files describe package metadata and platform integration; they do not add Tauri or WebView to those applications. The separately published `liora-webview` crate is opt-in and is not used by either app.

Real packaging resets `target/packages/<app>/<platform>/<font-variant>/` before running the package backends, so older generated artifacts cannot enter the current manifest. This replaces all prior formats in that selected directory; sibling app/platform/font-variant directories are preserved. Dry runs do not reset or create package output directories.

The root `target/packages/package-manifest.json`, `checksums.txt`, and `release-notes.md` summarize recorded outputs across app/platform/font-variant directories. A successful package command requires every requested format, replaces entries for its selected directories, and retains other existing artifacts only after their integrity still matches. Retained entries keep their original version, target, source commit and expected signing state; they are not relabeled as the current build. Missing artifacts are removed from the inventory. A malformed manifest, changed artifact, mismatched checksum algorithm or wrong filesystem kind fails the command before rewriting these summaries. This inventory does not independently verify package signatures or certify all entries as one release candidate.

App bundles are directory artifacts with explicitly versioned `sha256-app-bundle-v1` integrity, not file SHA-256 or directory-size claims. The [pinned Unix byte format and limitations](../crates/liora-packager/README.md#app-bundle-integrity) cover real relative framework symlinks without following them. File checksums remain `sha256`; `checksums.txt` contains only those file entries, while JSON and release notes retain the labeled bundle digests. Existing consumers must honor `checksum.algorithm`; an App record using `sha256` or an unknown bundle algorithm is rejected rather than reinterpreted. No old published App directory records need conversion because the old collector omitted them. Package, smoke and non-dry install-smoke require each requested format, so a DMG alone cannot satisfy macOS defaults. App smoke checks a nonempty `Contents/Info.plist` and the expected nonempty executable regular file with execute permission; it does not parse plist schemas, launch apps, verify signatures or replace macOS-runner acceptance. Publication continues to exclude App bundles and their internals from downloadable release assets; the sibling DMG remains the distributable.

Real output preparation refuses symlinks and non-directory components anywhere from `target` through `packages/<app>/<platform>/<font-variant>` before resetting the selected output or invoking a package backend. It does not follow links to guess an owned backing directory. Dry-run output preparation remains non-mutating. These metadata checks reject existing linked paths; they are not a sandbox or a race-free filesystem transaction.

Before a real package generation can replace output, retained sibling records are validated and the prior manifest, checksums and release notes are invalidated. Failed generation or summary writing leaves no prior usable-looking summaries; dry runs preserve them. Only a successful generation publishes a new summary set.

`package install-smoke` rejects combining `--dry-run` with `--execute-install`; select either plan-only dry-run or explicit execution.


## Reviewed packaging backend

Linux uses the permission-corrected CLI banner **0.11.8+liora.1**; macOS and Windows use upstream **0.11.8**. From the repository root:

```bash
# Linux: reuse an already installed patched CLI, otherwise build the pinned source.
bash scripts/install_cargo_packager.sh
# macOS / Windows:
cargo install cargo-packager --version =0.11.8 --locked
```

Linux installation needs Git, Bash and the Rust toolchain. The optional `bash scripts/install_cargo_packager.sh --self-check` additionally needs Python3 and checks the exact source patch and real file permissions without installing the tool or building an AppImage. Normal installation only verifies the pinned checkout, checks/applies the patch, performs locked Cargo installation and verifies the selected CLI banner.

The Linux script checks out full upstream commit `9e88b74ffb5531acf59c8bc371189a5e82b927d2`, checks and applies `packaging/cargo-packager-appimage-permissions.patch`, then uses ordinary `cargo install --path ... --locked`. The upstream Cargo package version and lockfile remain unchanged; only the CLI banner identifies the patch. The upstream Apache-2.0/MIT license and copyright notices remain in that checkout. The patch creates downloaded executables/build scripts with mode0755 and stages AppRun with `install -m 0755`, including old cached modes and restrictive umasks. It does not modify installed caches or completed package outputs. Checkout, patch and install failures stop installation visibly.

The [official 0.11.8 release](https://github.com/crabnebula-dev/cargo-packager/releases/tag/cargo-packager-v0.11.8) is still the newest published release reviewed for this fix. Before real packaging, xtask requires the platform's exact CLI banner before building apps or replacing output. Stock0.11.8 is rejected on Linux. Dry runs and RPM/portable-only packaging do not require this backend. Each backend-produced artifact records its observed version as nullable `cargoPackagerVersion`; retained siblings and historical records are never relabeled.

This binds the backend release, not every downloaded platform tool or installer behavior. Real Windows/macOS install, upgrade, reinstall, downgrade, uninstall, data-preservation and rollback acceptance remain dedicated platform gates; the pin is not evidence those gates passed.

## Icon set

The icon set is generated from deterministic SVG sources in `packaging/icons/`:

- `liora.*` — main Liora component-library brand logo.
- `liora-gallery.*` — application icon for `liora-gallery` packages; component-grid mark.
- `liora-docs.*` — application icon for `liora-docs` packages; document/fold mark.

Each icon currently ships as:

- `.svg` source, committed for future edits.
- `.png` 512x512 8-bit RGBA app icon used by generic package metadata.
- `hicolor/<size>x<size>/apps/*.png` Linux application-menu/taskbar icons for 16/24/32/48/64/128/256/512 sizes.
- `.ico` multi-size Windows icon.
- `.icns` multi-size macOS icon.

Regenerate these assets from the SVG sources when the brand mark changes. The
packaging validator checks that all required icon files exist and have the
expected file headers. Runtime tray icons are app-owned assets under
`apps/liora-gallery/assets/tray-icons/` and `apps/liora-docs/assets/tray-icons/`.
Window header marks live under each app's `assets/status-icons/` directory, and
bottom status-bar state icons live under each app's `assets/status-bar-icons/`
directory. These assets intentionally do not live inside the reusable
`liora-tray` SDK crate.

## Desktop integration policy

Liora packages must register app launchers with each platform's native application center:

- Linux `.deb` / `.AppImage` / RPM install `.desktop`, AppStream metainfo, SVG icons, and hicolor PNG icons so GNOME, KDE/Plasma, and other desktop environments can resolve `app_id` icons.
- Linux portable `.tar.gz` archives include `install-desktop.sh` and `uninstall-desktop.sh` to copy the same desktop entry and hicolor icons into the current user's XDG data directory.
- macOS `.app` / `.dmg` rely on the bundle `Info.plist` generated from `productName`, bundle identifier, category, and `.icns` icon; dragging the app into `/Applications` registers it with LaunchServices/Launchpad.
- Windows NSIS and WiX installers create Start Menu shortcuts through cargo-packager's default templates, assign the app `.ico` to installer/package metadata, and remove those shortcuts during uninstall. Each Windows app binary also embeds its own `.ico` through a Windows-only `build.rs`, so Start Menu and Desktop shortcuts resolve the target executable icon. The Liora packager intentionally does not add an extra WiX shortcut fragment, because cargo-packager already emits the Start Menu shortcut and a second fragment would duplicate launchers.

Runtime install/run/uninstall smoke results in `scripts/runtime_verify.py` fail if DEB/RPM/NSIS/MSI removal fails or leaves the installed Gallery executable behind. Linux additionally checks package-database absence (DEB residual configuration is allowed); NSIS requires a synchronously completed uninstaller. These checks happen before temporary-directory cleanup and preserve primary failures alongside cleanup diagnostics. They do not certify shortcuts, registry/data preservation, upgrades, or rollback; those require real-platform acceptance.
