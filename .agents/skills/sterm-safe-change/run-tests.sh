#!/usr/bin/env bash
# Run the unit test baseline with an isolated HOME.
# Usage: run-tests.sh <output-dir>
set -u

out_dir="${1:?usage: run-tests.sh <output-dir>}"
mkdir -p "$out_dir"
out_dir="$(cd "$out_dir" && pwd)"
cd "$(git -C "$(dirname "$(readlink -f "$0")")" rev-parse --show-toplevel)" || exit 1

export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export PATH="$CARGO_HOME/bin:$PATH"
export CARGO_PROFILE_DEV_DEBUG=0

test_home="$(mktemp -d)"
trap 'rm -rf "$test_home"' EXIT
export HOME="$test_home"
export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share"
export XDG_STATE_HOME="$HOME/.local/state" XDG_CACHE_HOME="$HOME/.cache"
git config --global user.name test
git config --global user.email test@example.invalid
git config --global init.defaultBranch main

# Unit tests must not open windows on the real desktop.
unset DISPLAY WAYLAND_DISPLAY

# --lib --bins --tests skips crates/onboarding/examples, which do not compile.
nice -n 10 cargo nextest run -j 8 --no-fail-fast --workspace \
    --exclude command-signatures-v2 --exclude integration --lib --bins --tests \
    >"$out_dir/workspace.log" 2>&1
workspace_rc=$?
nice -n 10 cargo nextest run -j 8 --no-fail-fast -p warp_completer --features v2 \
    >"$out_dir/completer-v2.log" 2>&1
completer_rc=$?
# Integration tests drive a real window, so give them a virtual X server.
xvfb-run -a -s '-screen 0 1920x1080x24' \
    nice -n 10 cargo nextest run -j 8 --no-fail-fast -p integration \
    >"$out_dir/integration.log" 2>&1
integration_rc=$?

for name in workspace completer-v2 integration; do
    echo "== $name"
    grep -E '^ *Summary' "$out_dir/$name.log"
    grep -E '^ *(FAIL|TIMEOUT|SIGSEGV|SIGABRT|ABORT) \[' "$out_dir/$name.log" |
        sed -E 's/^ *([A-Z]+) \[[^]]*\] *(\([^)]*\))? */\1 /' | sort -u >"$out_dir/$name.failed"
    echo "failed: $(wc -l <"$out_dir/$name.failed")"
    head -60 "$out_dir/$name.failed"
done
echo "workspace_rc=$workspace_rc completer_rc=$completer_rc integration_rc=$integration_rc"
