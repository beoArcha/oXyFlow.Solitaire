#!/bin/sh
set -eu

PKG_IDENTIFIER="com.oxyflow.oxysol"

usage() {
    printf '%s\n' 'Usage: build/test-macos-package.sh --package <path> --expected-version <ver> [--portable <path>]' >&2
    exit 1
}

pkg=""
expected_version=""
portable=""

while [ $# -gt 0 ]; do
    case "$1" in
        --package)
            [ $# -ge 2 ] || usage
            pkg="$2"
            shift 2
            ;;
        --expected-version)
            [ $# -ge 2 ] || usage
            expected_version="$2"
            shift 2
            ;;
        --portable)
            [ $# -ge 2 ] || usage
            portable="$2"
            shift 2
            ;;
        --help|-h)
            usage
            ;;
        *)
            printf 'Unknown argument: %s\n' "$1" >&2
            usage
            ;;
    esac
done

[ -n "$pkg" ] && [ -n "$expected_version" ] || usage
[ -f "$pkg" ] || { printf 'Package file not found: %s\n' "$pkg" >&2; exit 1; }
bare_version=${expected_version#v}

installed_files="
/usr/local/bin/oxysol
/usr/local/share/doc/oxysol/LICENSE
/usr/local/share/doc/oxysol/README.md
/usr/local/share/doc/oxysol/THIRD-PARTY-LICENSES.md
/usr/local/share/doc/oxysol/fonts/OFL.txt
/usr/local/share/doc/oxysol/fonts/NOTICE.md
/Library/Fonts/oXySolMono-Regular.ttf
"

printf '==> Installing %s\n' "$pkg"
sudo installer -pkg "$pkg" -target /

printf '==> Checking installed files and absence of oxysol.portable\n'
for path in $installed_files; do
    if [ ! -f "$path" ]; then
        printf 'Missing installed file: %s\n' "$path" >&2
        exit 1
    fi
done
if [ -e /usr/local/bin/oxysol.portable ]; then
    printf '%s\n' 'Package must not install /usr/local/bin/oxysol.portable' >&2
    exit 1
fi

printf '==> Checking oxysol --version\n'
ver_out=$(/usr/local/bin/oxysol --version)
printf '%s\n' "$ver_out"
printf '%s\n' "$ver_out" | grep -F "$bare_version"

printf '==> Checking ad-hoc Mach-O signature\n'
sig_out=$(codesign -dv --verbose=2 /usr/local/bin/oxysol 2>&1)
printf '%s\n' "$sig_out"
printf '%s\n' "$sig_out" | grep -F 'Signature=adhoc'

if [ -n "$portable" ]; then
    printf '==> Checking portable archive: %s\n' "$portable"
    pdir=$(mktemp -d "${TMPDIR:-/tmp}/oxysol-macos-portable-test.XXXXXX")
    trap 'rm -rf "$pdir"' EXIT INT TERM
    tar -xzf "$portable" -C "$pdir"
    pbin=$(find "$pdir" -type f -name oxysol | head -n 1)
    pmarker=$(find "$pdir" -type f -name oxysol.portable | head -n 1)
    pfont_script=$(find "$pdir" -type f -name fonts.sh | head -n 1)
    pfont_list=$(find "$pdir" -type f -name fonts.tsv | head -n 1)
    [ -n "$pbin" ] || { printf '%s\n' 'Portable archive is missing oxysol binary' >&2; exit 1; }
    [ -n "$pmarker" ] || { printf '%s\n' 'Portable archive is missing oxysol.portable marker' >&2; exit 1; }
    [ -n "$pfont_script" ] || { printf '%s\n' 'Portable archive is missing fonts.sh helper' >&2; exit 1; }
    [ -n "$pfont_list" ] || { printf '%s\n' 'Portable archive is missing fonts.tsv list' >&2; exit 1; }
    pver=$("$pbin" --version)
    printf '%s\n' "$pver"
    printf '%s\n' "$pver" | grep -F "$bare_version"
    rm -rf "$pdir"
    trap - EXIT INT TERM
fi

printf '==> Uninstalling %s\n' "$PKG_IDENTIFIER"
sudo pkgutil --forget "$PKG_IDENTIFIER"
for path in $installed_files; do
    sudo rm -f "$path"
done
sudo rmdir /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol 2>/dev/null || true

printf '==> Verifying nothing is left\n'
for path in $installed_files /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol; do
    if [ -e "$path" ]; then
        printf 'Leftover path after uninstall: %s\n' "$path" >&2
        exit 1
    fi
done
if pkgutil --pkgs | grep -Fx "$PKG_IDENTIFIER"; then
    printf 'Package receipt still present after forget: %s\n' "$PKG_IDENTIFIER" >&2
    exit 1
fi
printf 'PASS: %s verified cleanly\n' "$(basename "$pkg")"
