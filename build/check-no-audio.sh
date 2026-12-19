#!/bin/sh
# Lint and test the game without the audio feature, the way the static Linux
# archives are built. Only two tests exist without audio (src/audio/tests.rs);
# Clippy compiles everything else.
set -eu

cd "$(dirname "$0")/.."
cargo clippy --no-default-features -p oxysol --all-targets -- -D warnings
cargo test --no-default-features -p oxysol --lib -- not_built
