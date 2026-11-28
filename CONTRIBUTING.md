# Contributing to Liora

Liora is developed as a pure Rust + GPUI native component library. Contributions must preserve that architecture.

## Ground rules

- Do not convert Liora apps to Tauri.
- Do not introduce WebView, HTML/CSS/DOM, browser runtime, or frontend build systems as application runtime dependencies.
- Prefer improving existing components over adding parallel replacements.
- Keep diffs small, reversible, and covered by tests or docs checks.
- Update Gallery, Docs, snippets, and tests whenever public behavior changes.

## Local verification

The repository's `rust-toolchain.toml` selects Rust 1.100.1 with `rustfmt` for local checks. CI, native packaging, and SDK release workflows use the same version; update their action pins together with the toolchain file. To repair formatting, run `cargo +1.100.1 fmt --all` before the check below.

Before submitting a phase or PR, run the relevant targeted tests plus the standard gate:

```bash
cargo fmt --all --check
cargo check --workspace --all-targets
cargo test --workspace
cargo check -p liora-docs --bin check_snippets
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo run -p xtask -- package ci --all-apps --format platform-defaults --dry-run --skip-build
cargo run -p xtask -- package install-smoke --all-apps --format platform-defaults --dry-run
```

For documentation/adoption changes, also run:

```bash
cargo check -p liora-gallery
cargo check -p liora-docs
cargo doc --workspace --no-deps
```

## README synchronization

Every feature, bug fix, dependency update, platform behavior change, packaging change, or release-process change must explicitly check whether `README.md` and `README.zh-CN.md` need updates.

Update both READMEs in the same change when public behavior changes, especially for crate names/features, dependency instructions, GPUI revision or `[patch.crates-io]` policy, initialization APIs, theming, fonts, icons, window startup, tray behavior, component catalog/API examples, updater behavior, packaging, release assets, CI commands, MSRV, or troubleshooting guidance.

If README does not need a change, state that explicitly in the final PR/change summary.

## Component documentation standard

Every public component or new public configuration should have:

1. a Gallery example when visual behavior is involved;
2. a Docs page section;
3. compile-checked snippet coverage when code is shown;
4. a regression test for API shape, rendering policy, or docs wiring;
5. notes about keyboard, overlay, selection, drag, or performance behavior when relevant.

Docs pages should keep each effect next to its corresponding code block: effect → code → next effect → code.

## Release changes

Packaging and release changes must use `xtask package` and `liora-packager`. Update `docs/packaging-installer-technical-plan.md`, `apps/liora-docs/content/pages/packaging_workflow.md`, and `.context/system/overview.md and .context/system/risks.md` when release policy changes.

Formal release signing/notarization credentials must be provided only through protected release environments and secrets documented in `packaging/signing-policy.md`.
