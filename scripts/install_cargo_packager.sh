#!/usr/bin/env bash
set -euo pipefail

if [[ $# -gt 1 || ( $# -eq 1 && "$1" != --self-check ) ]]; then
  echo 'Usage: bash scripts/install_cargo_packager.sh [--self-check]' >&2
  exit 2
fi

if [[ "$(uname -s)" != Linux ]]; then
  echo 'This patched AppImage backend installer is Linux-only.' >&2
  exit 1
fi
if [[ $# -eq 0 ]] && [[ "$(cargo packager --version)" == 'cargo-packager 0.11.8+liora.1' ]]; then
  echo 'cargo-packager 0.11.8+liora.1 is already installed.'
  exit 0
fi

root="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
revision=9e88b74ffb5531acf59c8bc371189a5e82b927d2
source_dir="$(mktemp -d "${TMPDIR:-/tmp}/liora-cargo-packager.XXXXXX")"
trap 'rm -rf -- "$source_dir"' EXIT

git -C "$source_dir" init --quiet
git -C "$source_dir" fetch --depth 1 https://github.com/crabnebula-dev/cargo-packager.git "$revision"
git -C "$source_dir" checkout --quiet --detach FETCH_HEAD
[[ "$(git -C "$source_dir" rev-parse HEAD)" == "$revision" ]]
if [[ "${1:-}" == --self-check ]]; then
  python3 "$root/scripts/test_cargo_packager_permissions.py" "$source_dir"
  exit 0
fi
git -C "$source_dir" apply --check "$root/packaging/cargo-packager-appimage-permissions.patch"
git -C "$source_dir" apply "$root/packaging/cargo-packager-appimage-permissions.patch"
cargo install --path "$source_dir/crates/packager" --locked --force
[[ "$(cargo packager --version)" == 'cargo-packager 0.11.8+liora.1' ]]
