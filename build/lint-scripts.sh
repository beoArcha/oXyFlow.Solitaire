#!/bin/sh
# Check the syntax of the POSIX build scripts and lint them with ShellCheck.
set -eu

cd "$(dirname "$0")/.."
scripts="build/install.sh build/build-dev.sh build/check-no-audio.sh build/site-tag.sh build/test-build-dev.sh build/lint-scripts.sh packaging/fonts/fonts.sh"
for script in $scripts; do
    sh -n "$script"
done
# shellcheck disable=SC2086 # the list is split on purpose
shellcheck $scripts
