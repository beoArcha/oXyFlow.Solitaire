#!/bin/sh
# Check the syntax of every POSIX script under build/ and packaging/ and lint them with ShellCheck.
set -eu

cd "$(dirname "$0")/.."
list=$(find build packaging -type f -name '*.sh' | LC_ALL=C sort)
if [ -z "$list" ]; then
    printf '%s\n' 'No POSIX scripts found under build/ or packaging/.' >&2
    exit 1
fi

set --
while IFS= read -r script; do
    sh -n "$script"
    set -- "$@" "$script"
done <<EOF
$list
EOF
shellcheck "$@"
