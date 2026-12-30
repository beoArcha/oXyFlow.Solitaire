#!/bin/sh
set -eu

oxysol_bin='/usr/local/bin/oxysol'

if [ ! -x "$oxysol_bin" ]; then
    printf 'oXySol could not be started because %s is missing or not executable.\n' "$oxysol_bin" >&2
    printf '%s\n' 'Reinstall the oXySol package to restore it.' >&2
    printf '%s' 'Press Return to close this window.' >&2
    read -r _reply || true
    exit 127
fi

exec "$oxysol_bin"
