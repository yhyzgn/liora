# Packaging Workflow

Liora keeps its native application packaging in the repository instead of relying on Tauri. The workflow builds pure Rust + GPUI desktop applications, stages the raw release executables, then creates platform installer/package formats through `liora-packager` and backend tools.

This page documents the packaging pipeline used by this repository and the pieces that downstream projects usually need to copy.

## Scope

Liora publishes three kinds of release outputs:

- crates.io GPUI SDK — `liora` is the one-stop facade published to crates.io; `liora-theme`, `liora-core`, `liora-icons`, `liora-icons-lucide`, `liora-icons-antd`, `liora-icons-ionic`, `liora-icons-tabler`, `liora-icons-carbon`, `liora-icons-material`, `liora-components`, `liora-tray`, `liora-packager`, and `liora-updater` are published with Cargo's `gpui = 0.2.2` registry fallback and are verified through a downstream `[patch.crates-io]` override to the official Zed GPUI git revision.
- `liora-docs` raw executables — cross-platform runnable documentation binaries for Linux, macOS, and Windows.
- `liora-gallery` raw executables plus installers — the component gallery is both directly downloadable as a binary and packaged into the planned native installer formats.

The reusable packaging logic lives in:

- `crates/liora-packager` — generic package metadata, format decisions, generated backend config, manifest/checksum helpers. App identities, publisher/license metadata, icons, and application directories are supplied by the caller or repository-local `xtask`, not hardcoded in the SDK.
- `crates/liora-updater` — generic GitHub Release checks, caller-defined platform asset selection, cached downloads, checksum verification, and install plans. Gallery/Docs wire their own app-local selectors in their app crates; the SDK does not contain official app presets.

  Release tags are compared by SemVer precedence: a stable release is newer than a prerelease with the same core version (for example, `v0.6.2` follows `v0.6.2-rc.1`), numeric prerelease identifiers compare numerically, and build metadata does not affect ordering. Tags that are not valid SemVer versions sort below valid tags.

  Gallery/Docs resolve update storage with `private_update_cache_dir(app, current_package_version, override_base)`. By default it uses the OS cache directory plus `liora-updates/app/version`; `LIORA_UPDATE_CACHE` supplies an absolute base, not an unvalidated temporary destination. Unsafe directory ownership, writable ancestors or app/version aliases fail through the existing update error panel with no shared-temp fallback. The returned resolved path is retained for the download and install plan. This protection excludes administrators and same-user processes; raw SDK download APIs still require a caller-controlled directory chain and do not secure arbitrary shared paths. See the updater README for Unix/macOS ACL and Windows local ACL-volume boundaries.

  Gallery/Docs serialize their Check and Download actions: while one request is running, both controls and Install Plan are disabled, and their handlers also reject conflicting invocations. Starting a check or download clears the previous install plan. Only a successful, verified download supplies a new plan; failures and up-to-date results cannot keep an earlier plan enabled. Once the request finishes, another check/download is allowed. Independent SDK callers retain responsibility for their own request coordination.

  Manual install plans display instructions; they do not launch a command or report installation started. A successful installer-command spawn reports only that it launched, not that installation completed. The host reaps the launched process in the background without interpreting its exit status as installation success. Both are terminal presentations rather than active update requests, so they do not keep a busy indicator or lock later checks/downloads. Gallery and Docs resolve update status labels in the active locale. Installer completion and cancellation remain caller-owned; no elevation or system trust changes happen automatically.

  Both About update panels render errors with the current theme's danger color and preserve the original error text; other states keep their existing primary color. Docs gives its About panel a native vertical scroll viewport so long explanations and wrapped actions remain reachable in narrow or short windows. Other documentation pages retain their existing virtualized scroll ownership.

  SHA-256 entries match the complete asset name, not its first whitespace-separated word. Unescaped text/binary checksum rows retain filename spaces and literal leading `*`; a manifest row for `sample.AppImage debug` cannot authorize downloading `sample.AppImage`. Escaped-filename records are not supported. A matching checksum is integrity evidence against that manifest, not an independent publisher signature.

- `xtask` — command-line entry point used locally and by CI.
- `.github/workflows/ci.yml` — ordinary quality gate for every pull request and `main` push.
- `.github/workflows/package.yml` — GitHub Actions preview/release pipeline for native app binaries and Gallery installers.
- `.github/workflows/release-sdk.yml` — GitHub Actions workflow that audits SDK crate metadata, packages the publishable crates, verifies a patched downstream consumer, and publishes all Liora SDK crates to crates.io in dependency order.
- `.github/workflows/runtime-verify.yml` — independent runtime verification workflow that starts after the native package workflow, downloads the produced binaries/installers, runs platform smoke checks on Linux/macOS/Windows runners, uploads machine-readable and Markdown reports, and appends the summary to the GitHub Release body for tagged releases.
- `scripts/runtime_verify.py` — shared runner-safe verifier used by the workflow for raw executable launch checks and package install/run/uninstall smoke checks.
- `packaging/` — icons, desktop metadata, macOS/Windows/Linux package resources.

## Local Commands

Validate packaging resources before building installers:

```bash
cargo run -p xtask -- package validate
```

Check release readiness policy gates before publishing:

```bash
cargo run -p xtask -- package release-readiness
```

The readiness command writes `target/packages/release-readiness.md` and checks packaging layout, explicit license policy, release tag/version policy, signing/notarization input policy, and the GitHub Release workflow wiring.

Build release binaries only:

```bash
cargo run -p xtask -- package build --all-apps --font-variant without-fonts
cargo run -p xtask -- package build --all-apps --font-variant with-fonts
```

Generate backend configs without building packages:

```bash
cargo run -p xtask -- package ci --all-apps --format platform-defaults --dry-run --skip-build
```

Build the planned Gallery installer/package formats:

```bash
cargo run -p xtask -- package ci --app gallery --format platform-defaults
```

Build one Gallery format:

```bash
cargo run -p xtask -- package ci --app gallery --format deb
```

Docs is intentionally distributed from this repository as raw executables only. Do not add Docs installer generation to `package.yml` unless the release policy changes.

## Workflow Responsibilities

Liora intentionally separates ordinary quality gates from packaging/release generation:

| Workflow | Trigger | Responsibility | Should publish release assets? |
| --- | --- | --- | --- |
| `.github/workflows/ci.yml` | pull requests, `main` pushes, manual dispatch | Fast correctness gate split into two jobs: `rust-quality` runs formatting, workspace check/test, and docs snippets with native Linux build dependencies; `packaging-dry-run` runs package metadata validation, packaging dry-run, and install-smoke dry-run with only lightweight packaging prerequisites. | No. It must not upload installers or mutate GitHub Releases. |
| `.github/workflows/package.yml` | `main` pushes, `v*` tags, manual dispatch | Native app release matrix for Linux/macOS/Windows: build raw release binaries for Docs/Gallery, generate installer/package artifacts for Gallery only, smoke Gallery package outputs, and plan Gallery install/uninstall checks. | Only `v*` tag runs publish GitHub Release assets. `main` runs produce preview Actions artifacts for QA. |
| `.github/workflows/release-sdk.yml` | manual dispatch, `v*` tags | SDK crate pipeline: static manifest audit verifies official `zed-industries/zed` pins, crates.io publish metadata, Cargo multiple-location `gpui` fallback, package archives, and a patched downstream consumer smoke check. | Only explicit `publish=true` manual runs or `v*` tags publish SDK crates to crates.io. Package verification alone never publishes. |
| `.github/workflows/runtime-verify.yml` | successful completion of `package.yml`, manual dispatch | Runtime gate for built release assets: launches raw Docs/Gallery executables, performs runner-safe Gallery package install/run/uninstall checks on the matching OS, and writes JSON/Markdown reports. | It does not create release assets. For `v*` releases it updates the existing GitHub Release body with the runtime verification report. |

Because Cargo does not allow crates.io packages to depend on git-only dependencies, Liora publishes SDK crates with Cargo's multiple-location `gpui` dependency: local development uses the official Zed git rev, while crates.io receives the registry fallback. Downstream applications should depend on `liora` from crates.io and add `[patch.crates-io] gpui = { git = "https://github.com/zed-industries/zed", rev = "..." }` so every transitive GPUI dependency resolves to the matching official Zed commit.

Keep `ci.yml` small and dependency-light enough to run on every code change. The workflow intentionally separates `rust-quality` from `packaging-dry-run` so package metadata changes can fail quickly without waiting for the full native workspace test job, and so packaging dry-run does not inherit GTK/Wayland/X11 dependencies it does not use. Keep `package.yml` responsible for expensive platform-specific app builds, raw binary staging, Gallery installer artifacts, grouped changelog generation, and GitHub Release publishing. Keep `release-sdk.yml` responsible for SDK metadata audits, patched-consumer verification, and crates.io package publication; it is the only workflow that may read `CRATES_IO_TOKEN` or call `cargo publish`. If a new package validation can run without real backend artifacts, add it to both workflows: `ci.yml` as a dry-run gate and `package.yml` before packaging. If a step builds installers, uploads artifacts, or calls `gh release`, it belongs only in `package.yml`. If a step publishes crates.io SDK crates, it belongs only in `release-sdk.yml`.

## CI Pipeline Steps

The packaging workflow runs on `push` to `main`, on `v*` tags, and by manual dispatch. The ordinary quality workflow also runs on pull requests and `main` pushes, but it stops at validation/dry-run gates.

### 1. Checkout and Rust toolchain

The workflow checks out the repository, installs the stable Rust toolchain, restores the cargo cache, and forces the toolchain cargo shim onto `PATH`. The cargo shim step avoids hosted-runner cache issues where an older cargo launcher may accidentally invoke `rustup-init`.

### 2. Configure package channel

The workflow derives the package channel and version from the Git ref:

- `main` push: `preview`
- `v*` tag: `release`

Preview versions use this shape:

```text
<base-version>-preview.<github-run-number>.<short-sha>
```

Release versions come from the tag name without the leading `v`.

### 3. Install platform packaging prerequisites

Linux installs GTK/Wayland/X11/audio/font/icon/rpm prerequisites plus `cargo-packager` and `cargo-generate-rpm`.

macOS installs `cargo-packager`.

Windows installs `cargo-packager`. Preview Windows builds intentionally use NSIS only because MSI requires a numeric-only Windows Installer version and does not accept Liora preview metadata like `<base-version>-preview.123.abcdef0`.

Linux installs the pinned permission-corrected backend with `bash scripts/install_cargo_packager.sh` from the repository root; an existing `cargo-packager 0.11.8+liora.1` is reused. The script checks out upstream commit `9e88b74ffb5531acf59c8bc371189a5e82b927d2`, checks/applies the repository patch, and runs ordinary locked Cargo installation without changing upstream package versions or its lockfile. Downloaded executables/build scripts and the staged AppRun receive mode0755 even with umask077 or old cached modes. macOS and Windows retain `cargo install cargo-packager --version =0.11.8 --locked`. Real packaging requires the exact platform CLI banner before building or replacing output and records it as `cargoPackagerVersion`; historical records remain unchanged. Dry runs and RPM/portable-only packaging do not invoke this version check. See `packaging/README.md` for source, licensing and the still-required native installer acceptance gates.

### 4. Validate and test packaging logic

CI runs:

```bash
cargo run -p xtask -- package validate
cargo run -p xtask -- package release-readiness
cargo test -p liora-packager
```

Validation catches missing icons, desktop metadata, package resources, generated config prerequisites, release policy gaps, and missing strict signing inputs before the expensive package step.

### Packaging filesystem boundaries

Generated backend configs reject symlinked destinations and ancestors, including dangling links, before writing through an exclusively created sibling file and replacing the destination entry without truncating a hard-linked outside file

Generated icon directories remain optional when absent, but existing roots, ancestors and descendants must not be symlinks or special filesystem entries; the CLI repeats resource validation after builds and before replacing selected package outputs, and portable staging rejects linked icon/font sources rather than following or silently omitting them

These checks cover a stable local packaging tree, not concurrent filesystem replacement or authenticated resource provenance; ordinary caller-owned files and hard links may still supply package content, and `--skip-build` does not authenticate them against source or release manifests

Downstream SDK callers must run the layout validator before consuming the string-returning backend config renderers; generating a config string alone does not validate its filesystem inputs

### 5. Build raw runnable binaries

CI builds release-mode application executables before packaging. `all` builds both runnable apps; `docs` builds only Docs; `gallery` builds only Gallery:

```bash
cargo run -p xtask -- package build --all-apps --font-variant without-fonts
cargo run -p xtask -- package build --all-apps --font-variant with-fonts
```

The built programs are staged under `target/liora-raw-binaries/<without-fonts|with-fonts>/...` with a `checksums.txt` file and uploaded as a separate Actions artifact named:

```text
liora-<preview|release>-binaries-<platform>
```

> Project-specific note: raw executables are first-class release outputs. Docs is released as cross-platform raw executables only. Gallery is released as raw executables and as installer/package artifacts.

### 6. Build installer/package artifacts

After raw binaries are built, build each Gallery font variant immediately before packaging that variant. `--skip-build` reuses the current release executable; it does not select or validate its embedded-font features:

```bash
cargo run -p xtask -- package build --app gallery --font-variant without-fonts
cargo run -p xtask -- package ci --app gallery --format platform-defaults --skip-build --font-variant without-fonts
cargo run -p xtask -- package build --app gallery --font-variant with-fonts
cargo run -p xtask -- package ci --app gallery --format platform-defaults --skip-build --font-variant with-fonts
```

Generated Gallery package outputs are uploaded as:

```text
liora-<preview|release>-gallery-packages-<platform>
```

The Actions package artifact bundle includes generated backend TOML files and package manifest/checksum/release-note files under `target/packages/`; the public GitHub Release uploads distributable binaries/installers/archives, `SHA256SUMS.txt`, and the RPM publisher public key/fingerprint. Public asset names include `without-fonts` or `with-fonts`: default `without-fonts` assets are smaller and do not bundle app font files, while `with-fonts` assets include MiSans resources or embedded fallback where applicable. The manifest records `version`, `platform`, `targetTriple`, optional `gitSha`, format, path, checksum, and expected signing state.

The root manifest, checksums and generated notes retain recorded sibling app/platform/font-variant outputs instead of losing the first variant when the second command runs. Rebuilding one selected directory replaces all of its prior entries, even when no artifacts are found. Retained files must still match their recorded SHA-256 and keep their original version, target, source commit and expected signing state; missing files are omitted. Invalid metadata or changed/non-regular retained files fail before these summaries are rewritten. This is a local output inventory, not a signature-verification result or proof that all entries belong to the current release candidate.

Linux `.deb` and `.rpm` configs include explicit runtime dependency metadata for GTK3, Ayatana/AppIndicator, X11/Wayland, xkbcommon, fontconfig/freetype, Vulkan, ALSA, and xdg desktop integration.

RPM generation uses `cargo-generate-rpm 0.21.0 --signing-key` when `LIORA_RPM_SIGNING_KEY` points to an ASCII-armored, unencrypted private key. Tagged releases require both the protected `LIORA_RPM_SIGNING_PRIVATE_KEY` secret and the separately provisioned `LIORA_RPM_SIGNING_FINGERPRINT` repository variable (the complete 40-digit v4 fingerprint). CI compares the secret key to the pinned fingerprint before signing both variants, then verifies each package in an isolated RPM keyring. Release assets include `RPM-GPG-KEY-liora` and its verified fingerprint; the private key stays in temporary CI storage and is removed even on failure.

**Generate the release signing credentials once.** On a trusted owner machine, install GnuPG 2.4+ and GitHub CLI (`gh`). Use the same dedicated Bash session for both blocks below and replace the example email with your own release contact. These are publisher setup steps, not requirements for users installing Liora.

```bash
set -euo pipefail
umask 077
RPM_SIGNING_DIR="$(mktemp -d "$HOME/liora-rpm-signing.XXXXXX")"
export GNUPGHOME="$RPM_SIGNING_DIR/gnupg"
mkdir -m 700 "$GNUPGHOME"
RPM_KEY_UID="Liora RPM Release Signing <releases@your-domain.example>"

gpg --batch --pinentry-mode loopback --passphrase '' \
  --quick-generate-key "$RPM_KEY_UID" rsa4096 sign 2y
RPM_FINGERPRINT="$(gpg --batch --with-colons --list-secret-keys "$RPM_KEY_UID" |
  awk -F: '$1 == "fpr" { print $10; exit }')"
[[ "$RPM_FINGERPRINT" =~ ^[[:xdigit:]]{40}$ ]]
gpg --batch --armor --export-secret-keys "$RPM_FINGERPRINT" \
  > "$RPM_SIGNING_DIR/rpm-signing-key.asc"
gpg --batch --armor --export "$RPM_FINGERPRINT" \
  > "$RPM_SIGNING_DIR/RPM-GPG-KEY-liora"
gpg --show-keys --with-fingerprint "$RPM_SIGNING_DIR/RPM-GPG-KEY-liora"
printf 'Fingerprint: %s\nSigning directory: %s\n' "$RPM_FINGERPRINT" "$RPM_SIGNING_DIR"
```

This creates an unencrypted RSA-4096, signing-only OpenPGP v4 key with a two-year expiry, plus private/public exports outside the checkout. The backend does not accept a private-key passphrase. Stop if the fingerprint is not 40 hex digits; never truncate it. Keep the private directory out of Git, logs, chat, and release assets; never use a personal key.

**Configure repository Actions settings.** Check the displayed public fingerprint, authenticate with an account allowed to manage the repository, and change `GH_REPO` for a fork.

| GitHub Actions setting | Value |
| --- | --- |
| Repository **Secret** `LIORA_RPM_SIGNING_PRIVATE_KEY` | Entire contents of `rpm-signing-key.asc`, including `BEGIN/END PGP PRIVATE KEY BLOCK`; not a file path or public key |
| Repository **Variable** `LIORA_RPM_SIGNING_FINGERPRINT` | Full 40-hex-digit **primary-key** fingerprint; public, not a short key ID or a separately generated random value |

```bash
gh auth login
GH_REPO="yhyzgn/liora" # Change this for your fork.
gh secret set LIORA_RPM_SIGNING_PRIVATE_KEY --repo "$GH_REPO" \
  < "$RPM_SIGNING_DIR/rpm-signing-key.asc"
gh variable set LIORA_RPM_SIGNING_FINGERPRINT --repo "$GH_REPO" \
  --body "$RPM_FINGERPRINT"
gh secret list --repo "$GH_REPO"
gh variable get LIORA_RPM_SIGNING_FINGERPRINT --repo "$GH_REPO"
```

The secret is uploaded from the file over standard input, not placed in a command-line argument. `gh secret list` shows only names; compare the public value from `gh variable get` with the generation output. In the GitHub UI, use **Settings → Secrets and variables → Actions → Secrets → New repository secret** for the private file's text and **Variables → New repository variable** for the fingerprint. The current job reads repository settings, not environment-only values: an Environment must be explicitly bound to the workflow job before its credentials can be used. Protect release tags and workflow write access; repository secrets alone do not add approval gates.

**Publish and preserve the identity.** Distribute the full fingerprint and public key via a separately managed owner-controlled channel independent of GitHub. Back up the private export and the revocation certificate in `$GNUPGHOME/openpgp-revocs.d/` to encrypted offline storage before removing the working copy. Reuse this key across releases. Before its two-year expiry, renew and re-export/update the secret and public key; a deliberate replacement key requires updating both GitHub settings and independently announcing the new fingerprint. See the [full signing setup and renewal guide](https://github.com/yhyzgn/liora/blob/main/packaging/signing-policy.md#rpm-build-and-release-signing).

For first installation, independently confirm the publisher's full fingerprint, import that public key with `sudo rpm --import RPM-GPG-KEY-liora`, and require `rpmkeys --define '_pkgverify_level all' --checksig ./package.rpm` to succeed before installing. Use `sudo dnf --setopt=localpkg_gpgcheck=1 install ./package.rpm` on Fedora/RHEL or `sudo zypper install ./package.rpm` on openSUSE/SLES. Keep the key for subsequent updates. A fingerprint asset beside a public key on the same release is not an independent trust anchor. The updater returns a manual RPM install plan; it never imports trust or re-signs downloads. Fedora's `rpm-setup-autosign` configures `rpmbuild` only, not this backend. See `packaging/signing-policy.md` for local autosign exports and trust boundaries. Signature compatibility does not guarantee matching distro dependency names or ABI.

Portable `.tar.gz` is generated by Liora's supplemental backend, not by mapping to Arch pacman packages. It stages the release binary, PNG/SVG icons, Linux desktop/metainfo files, a top-level launcher script, and a README, then writes:

```text
<package>-<version>-<platform>-<target-triple>-<without-fonts|with-fonts>.tar.gz
```

### 7. Smoke package artifacts

When package files exist, CI runs a runner-safe smoke gate before upload:

```bash
cargo run -p xtask -- package smoke --app gallery --format platform-defaults
```

The verifier extracts portable archives with Python's `tarfile.data_filter`, which rejects traversal, unsafe links, and special files before checking their contents.

The smoke command validates package headers for distro/installer formats where possible and fully inspects portable `.tar.gz` archives for the expected binary, launcher, icons, README, and Linux desktop metadata.

CI then generates a runner-safe install/uninstall smoke plan:

```bash
cargo run -p xtask -- package install-smoke --app gallery --format platform-defaults
```

`install-smoke` defaults to plan-only mode: it validates the discovered artifacts, writes `target/packages/install-smoke-plan.md`, and prints the exact install, launch-smoke, and uninstall commands that should be used for each format. It does not mutate the runner or install system packages unless a developer explicitly passes `--execute-install`. The only executable path currently allowed by `--execute-install` is portable `.tar.gz`, which extracts to `target/install-smoke/`, requires regular non-symlink launcher and binary files, and removes the extraction tree on success or failure. For macOS `.app` artifacts, `install-smoke --dry-run` writes and prints a manual plan using the product-name bundle and exact `Contents/MacOS/<binary>`; its commands copy the bundle to a unique temporary directory, require that path to be a regular executable file using two separate checks, open the exact bundle with `open -W -n` (which waits until the user closes the app), then remove only the temporary copy. The dry run does not execute these commands, install system-wide, or sign the app; `.app` remains unsupported by `--execute-install`.

Portable Linux bundles include `install-desktop.sh`, which writes a user desktop entry pointing to the bundle's resolved launcher rather than relying on `PATH`. Keep the extracted bundle in place; rerun the script after moving it. `Exec` uses [Desktop Entry quoting and field-code escaping](https://specifications.freedesktop.org/desktop-entry-spec/latest/exec-variables.html), while `TryExec` uses the corresponding absolute path with [string escaping](https://specifications.freedesktop.org/desktop-entry-spec/latest/value-types.html). Paths containing `=` are passed as a quoted argument to `/bin/sh`, because the specification forbids `=` in the executable name itself. Distribution package templates are unchanged.

Printed Linux/macOS install-smoke commands use POSIX shell quoting. Windows plans target **interactive `cmd.exe /V:OFF`, not batch files**: run the mandatory `prepare` line first, then the printed install/uninstall command. The percent placeholder preserves literal `%` characters in artifact paths because [CMD variable substitution is not recursive](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/cmd#substituting-environment-variable-values); the destination's `%TEMP%` is intentionally expanded. Installer paths are double-quoted; NSIS `/D` remains the final, unquoted argument.
### 8. Preview artifacts

Every push to `main` produces preview artifacts for Linux, macOS, and Windows. These artifacts are retained for a shorter period and are intended for quick QA rather than public distribution. The preview matrix was runner-verified on GitHub Actions run `27613242837` for Linux, macOS, and Windows package generation, artifact smoke, raw binary upload, and package artifact upload.

### 9. Runtime verification report

After `package.yml` finishes successfully, `runtime-verify.yml` downloads the package run artifacts and verifies them on matching GitHub-hosted operating systems:

- Linux: raw executables are launched under `xvfb-run` when available; `.tar.gz` portable archives are extracted and launched; AppImage is run directly or through AppImage extraction fallback; `.deb` and `.rpm` packages are installed, launched, and removed in a runner-safe way.
- macOS: raw executables are launched long enough to prove startup; `.dmg` artifacts are mounted, the `.app` bundle is copied to a temporary directory, opened, and the image is detached.
- Windows: raw `.exe` files are launched; NSIS and MSI installers are installed silently into temporary locations where possible, the installed executable is launched, and uninstall cleanup must succeed. NSIS requires an uninstaller and runs it synchronously before checking removal.

The verifier treats a GUI process that remains alive until the smoke timeout as a successful startup. Each platform uploads JSON and Markdown reports, then the summary job publishes a combined runtime report. For tagged releases, the report is appended to the GitHub Release body between stable markers so repeated verification runs replace the previous report instead of duplicating it.

DEB/RPM/NSIS/MSI results are finalized after uninstall cleanup: a failing, timed-out, or unavailable uninstaller fails the check without replacing an earlier install/launch diagnostic. Linux also requires a successful package-database query showing the package no longer installed and removal of `/usr/bin/liora-gallery`; DEB residual configuration is allowed (`remove`, not `purge`). Windows checks that the installed Gallery executable is gone before temporary-directory teardown can hide residue. These bounded postconditions do not certify shortcuts, registry/data preservation, upgrades, or rollback; those remain real-platform release gates.

Every DMG attach attempt, including nonzero exit, timeout or spawn error, reaches one bounded detach attempt before temporary-directory teardown. Detach failures remain visible alongside the primary failure, without forced detach or retries.

Commands run in owned POSIX process groups or Windows Jobs. Windows roots are created suspended and assigned before resuming; roots and descendants are retired even after early root exit. Output capture is capped at 64 KiB and cleanup waits are bounded. POSIX groups are not a sandbox for programs that deliberately escape their group. A DMG `open` result proves only LaunchServices handoff, not ownership or survival of the launched app.

The separate macOS-only local bundle verifier is **not** an automatic workflow gate. When native execution is separately authorized, select one output directory from the combined font manifest:

```bash
python3 -m scripts.verify_macos_app target/packages/package-manifest.json target/packages/liora-gallery/macos/without-fonts
python3 -m scripts.verify_macos_app target/packages/package-manifest.json target/packages/liora-gallery/macos/with-fonts
```

It checks Gallery identity and the published `sha256-app-bundle-v1` integrity (including Unix modes, raw filename bytes and confined relative links), copies the selected bundle with `ditto`, rechecks the copy, and directly runs its owned executable for five seconds before cleanup. This is neither signature/notarization verification nor Windows/macOS runtime acceptance from Linux tests.

### 9. GitHub Release assets

When the workflow runs from a `v*` tag, the release job downloads both groups:

- `liora-release-gallery-packages-*`
- `liora-release-binaries-*`

It then selects only distributable files into `release-assets/`, gives them compact release names, generates grouped release notes with the asset table, writes one `SHA256SUMS.txt`, and uploads those files to the GitHub Release.

The Gallery package scan prunes `.app` directories case-insensitively before selecting regular files. A recognized package filename inside a bundle therefore cannot overwrite a sibling download or add a duplicate asset-index entry. Raw executables and supported package downloads remain included for both font variants; portable staging internals remain excluded.

The release notes include three sections:

1. grouped changelog by commit type (`feat`, `fix`, `docs`, `ci`, `build`, `refactor`, `perf`, `test`, `style`, `chore`, `revert`, and `Other`),
2. installer/package artifacts,
3. raw runnable binaries with a clear note that Docs is raw-only and Gallery also has installer artifacts. Generated `.md` notes, TOML configs, package manifests, and portable staging internals are kept out of public release assets.


### 10. Release readiness, signing, and notarization gates

P12 no longer treats signing, notarization, license policy, and real release validation as loose TODO notes. They are represented by explicit repository gates:

- `LICENSE.md` documents the current `LicenseRef-Liora` policy until the owner chooses a formal OSS or commercial license.
- `packaging/signing-policy.md` documents Linux RPM OpenPGP signing/trust, macOS `codesign`/`notarytool`/`stapler`, and Windows `signtool` inputs.
- `cargo run -p xtask -- package release-readiness` checks layout, license policy, release tag/version matching, signing inputs, and package workflow release wiring.
- `.github/workflows/ci.yml` runs the readiness gate in non-strict mode for ordinary validation.
- `.github/workflows/package.yml` requires a stable RPM signing key for every tagged release, independent of `LIORA_REQUIRE_SIGNING`; macOS/Windows retain the existing opt-in signing policy and unsigned-release notes.

For a public release, create a protected `vX.Y.Z` tag matching `crates/liora-packager/Cargo.toml` and configure the RPM signing secret before running `package.yml`. Missing RPM signing credentials or failed verification stop publication, even if `LIORA_ALLOW_UNSIGNED_RELEASE=true`. Configure the other documented secrets and `LIORA_REQUIRE_SIGNING=true` when enforcing macOS/Windows signing. Ordinary preview RPMs may remain unsigned; already published v0.5.0 assets are unchanged.


## Release Candidate Checklist

The repository-owned release-candidate checklist lives at `docs/release-candidate-checklist.md`. It covers the Liora 0.1.x release gate:

- local validation commands for formatting, workspace checks/tests, snippet checks, Rustdoc, packaging validation, release-readiness, dry-run packaging, install-smoke dry-run, and Gallery/Docs GUI smoke;
- package metadata expectations: SDK crates (`liora`, `liora-theme`, `liora-core`, `liora-icons`, `liora-icons-lucide`, `liora-icons-antd`, `liora-icons-ionic`, `liora-icons-tabler`, `liora-icons-carbon`, `liora-icons-material`, `liora-components`, `liora-tray`, `liora-packager`, `liora-updater`) use the repository license file and are crates.io-publishable; apps and `xtask` remain `publish = false`;
- the canonical app boundary: Gallery and Docs only, with no standalone `minimal-app` or `dashboard-app`;
- protected release-only work such as real `vX.Y.Z` tag publication, macOS notarization, Windows signing, and destructive system installer smoke tests.

## Downstream Project Guidance

If another GPUI project wants to reuse this packaging approach, copy the structure and keep only the pieces that match its product policy:

1. Keep `liora-packager`-style metadata for app id, binary name, icons, category, desktop metadata, and target formats.
2. Keep an `xtask` package command so local and CI packaging use the same path.
3. Keep `package validate` and packager unit tests in CI.
4. Use preview builds on branch pushes and release builds on version tags.
5. Upload installer/package artifacts for QA and releases.
6. Keep a neutral portable archive backend if users need a direct unpack-and-run fallback independent of distro package managers.
7. Split crates.io SDK publishing from app artifact publishing, and keep the crates.io token out of native app packaging jobs.
