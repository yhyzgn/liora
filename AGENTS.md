# Liora Repository Guide

## Operating rule

Follow the current user's task and the verified repository state. Do not resume, reconstruct, or prioritize historical tasks unless the user explicitly asks.

## Architecture

Liora is a Rust 2024 Cargo workspace for native desktop UI built with GPUI. The reusable SDK is split into focused crates for core runtime services, theme tokens, components, icons, tray integration, packaging, updating, and optional WebView embedding. `apps/liora-gallery` and `apps/liora-docs` are the canonical native applications and dogfooding surfaces.

- Keep SDK crates application-agnostic; application behavior belongs in Gallery, Docs, or the downstream host.
- Keep the default SDK, Gallery, Docs, and shared controls pure Rust with native GPUI. Do not add Tauri, HTML/CSS/DOM, browser runtime, or frontend build paths.
- `crates/liora-webview` is a separate, explicit opt-in WRY crate for downstream host-owned web content. It is not part of the facade, default SDK, Gallery, Docs, or other controls.
- Preserve the one-way dependency shape: applications consume SDK crates; reusable components may depend on core, theme, and icons, but SDK crates must not depend on application code.
- Stateful controls retain their GPUI entities and explicit event/state ownership. Keep overlays and global feedback in their established native layers.

## Dependency and source constraints

- Use the repository-maintained GPUI source and the immutable revision declared by the workspace `Cargo.toml`; do not introduce a second GPUI fork or a developer-local path into publishable manifests.
- Keep application platform features and root dependency patches explicit. A downstream host that uses GPUI types must use the same GPUI source and revision as the SDK.
- Keep the application-root AccessKit override limited to the explicitly documented third-party backport. Do not add unrelated dependency overrides.
- Keep public entry points thin, prefer existing component patterns, and avoid warning-suppression or lint-downgrade workarounds.
- Public behavior changes should update the relevant Gallery example, Docs page/snippet, and regression coverage when applicable.

## Verification

Run the smallest relevant focused check first, then the standard gates as needed:

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo check -p liora-docs --bin check_snippets
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo run -p xtask -- package ci --all-apps --format platform-defaults --dry-run --skip-build
cargo run -p xtask -- package install-smoke --all-apps --format platform-defaults --dry-run
git diff --check -- . ':(exclude).omx'
```

Select verification commands by the affected files and behavior; do not run unrelated workspace or application checks. Native runtime, accessibility, packaging installation, signing, notarization, and cross-platform checks require the relevant host or protected environment; compile/test success alone does not establish them.

## Release boundaries

- Packaging and release behavior goes through `xtask package` and `liora-packager`.
- Before a tag release, use `docs/release-candidate-checklist.md`, verify the package version matches the `vX.Y.Z` tag, and run the local validation and dry-run gates.
- Publish native app artifacts only through `.github/workflows/package.yml`; publish SDK crates only through `.github/workflows/release-sdk.yml`.
- Keep signing keys, notarization credentials, registry tokens, and other release secrets in protected environments. Do not commit them or run real publication from an ordinary development checkout.

## Change discipline

Prefer small, reversible, reviewable diffs. Preserve user-owned work, staged changes, stashes, and other worktrees. Verify the exact files and commands relevant to a change before claiming completion; do not treat historical reports as current evidence.
