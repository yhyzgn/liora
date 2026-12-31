#!/usr/bin/env bash
# Run from the repository root. Keep instrumentation and compositor settings
# outside the checkout's sources, and never send input to the host desktop.
set -euo pipefail
mkdir -p target
out=$(mktemp -d "$PWD/target/gallery-pilot.XXXXXXXX")
echo "Results directory: $out" >&2
export CARGO_TARGET_DIR
CARGO_TARGET_DIR=$(realpath -m "${PILOT_TARGET_DIR:-$out/build}")
export CARGO_INCREMENTAL=0
# The timed pair predates the shell ownership fix. Probe lifecycle on the
# repaired commit, keeping that change out of the timing comparison.
versions=(old new)
if [[ -v PROBE ]]; then versions=(fixed); fi
for version in "${versions[@]}"; do
    case $version in
        old) revision=b0b61882 ;;
        new) revision=0e46a26d ;;
        fixed) revision=0db238f9 ;;
    esac
    # A common export path allows Cargo to reuse unchanged dependencies.
    git archive "$revision" | tar -x -C "$out"
    # Archive timestamps predate the preceding build. Refresh the only SDK
    # source changed between these revisions so Cargo recompiles both versions.
    touch "$out/crates/liora-components/src/segmented.rs"
    main="$out/apps/liora-gallery/src/main.rs"
    sed -i '0,/launch_gallery_window(cx);/s//benchmark(cx);/' "$main"
    cat evidence/gallery-pilot/probe.rs >> "$main"
    (cd "$out" && cargo build --locked --release -p liora-gallery \
        --bin liora-gallery --features gpui/profiler)
    cp "$CARGO_TARGET_DIR/release/liora-gallery" "$out/$version"
done

# The session script inherits the compositor's Xwayland display. Keep stdout
# separate from KWin and application diagnostics so the result is valid JSONL.
cp evidence/gallery-pilot/sample.py "$out/"
cd "$out"
export HOME="$out/home" XDG_RUNTIME_DIR="$out/run" LC_ALL=C.UTF-8
export XDG_CONFIG_HOME="$HOME/.config" XDG_CACHE_HOME="$HOME/.cache" XDG_DATA_HOME="$HOME/.local/share"
mkdir -m 700 "$HOME" "$XDG_RUNTIME_DIR"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SESSION_MANAGER
cat > session <<'SESSION'
#!/bin/bash
exec python3 -u sample.py > results.jsonl
SESSION
chmod +x session
timeout 1500 dbus-run-session -- kwin_wayland --virtual --xwayland \
    --width 1440 --height 960 --no-lockscreen --no-global-shortcuts \
    --no-kactivities --exit-with-session "$out/session" > session.log 2>&1
# KWin may exit successfully when the child aborts. Require the complete series.
expected=30
if [[ -v PROBE ]]; then expected=3; fi
test "$(wc -l < results.jsonl)" -eq "$expected"
