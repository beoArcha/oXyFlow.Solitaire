#!/bin/sh
set -eu

script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
repo_root=$(dirname "$script_dir")

missing=""
command -v cargo >/dev/null 2>&1 || missing="$missing cargo"
command -v git >/dev/null 2>&1 || missing="$missing git"
command -v cc >/dev/null 2>&1 || missing="$missing cc"
if [ -n "$missing" ]; then
    printf 'Missing program(s):%s\n' "$missing" >&2
    printf '%s\n' 'Run build/install.sh --list for the install commands.' >&2
    exit 1
fi

fail() {
    printf '%s\n' "$1" >&2
    printf '%s\n' 'Run build/install.sh --list for the install commands.' >&2
    exit 1
}

cd "$repo_root"
cargo build -q -p oxysol-mcp --target-dir target/mcp-server || fail 'The MCP server build failed.'
(unset CARGO_BUILD_TARGET; cargo build -q --no-default-features --features dev-bridge --target-dir target/mcp) || fail 'The game build failed.'
