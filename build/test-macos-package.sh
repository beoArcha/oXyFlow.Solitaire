#!/bin/sh
set -eu

PKG_IDENTIFIER="com.oxyflow.oxysol"

usage() {
    printf '%s\n' 'Usage: build/test-macos-package.sh --package <path> --expected-version <ver> [--portable <path>] [--fonts-manifest <path>]' >&2
    exit 1
}

pkg=""
expected_version=""
portable=""
fonts_manifest=""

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
        --fonts-manifest)
            [ $# -ge 2 ] || usage
            fonts_manifest="$2"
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
if [ -z "$fonts_manifest" ]; then
    script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
    fonts_manifest="$script_dir/../packaging/fonts/fonts.tsv"
fi
[ -f "$fonts_manifest" ] || { printf 'Font manifest not found: %s\n' "$fonts_manifest" >&2; exit 1; }
bare_version=${expected_version#v}

tab=$(printf '\t')
cr=$(printf '\r')
base_files="
/usr/local/bin/oxysol
/usr/local/share/doc/oxysol/LICENSE
/usr/local/share/doc/oxysol/README.md
/usr/local/share/doc/oxysol/THIRD-PARTY-LICENSES.md
/usr/local/share/doc/oxysol/fonts/OFL.txt
/usr/local/share/doc/oxysol/fonts/NOTICE.md
"
font_files=""
font_count=0
line_no=0
while IFS= read -r raw || [ -n "$raw" ]; do
    line_no=$(( line_no + 1 ))
    line=${raw%"$cr"}
    case "$line" in
        ""|\#*) continue ;;
    esac
    IFS="$tab" read -r f_file _f_family _f_reg _f_src _f_arch f_extra <<EOF
$line
EOF
    if [ -n "${f_extra:-}" ] || [ -z "${f_file:-}" ]; then
        printf '%s:%s: expected 5 non-empty tab-separated columns.\n' "$fonts_manifest" "$line_no" >&2
        exit 1
    fi
    font_files="$font_files
/Library/Fonts/$f_file"
    font_count=$(( font_count + 1 ))
done < "$fonts_manifest"
[ "$font_count" -gt 0 ] || { printf '%s: font list contains no entries.\n' "$fonts_manifest" >&2; exit 1; }
installed_files="$base_files$font_files"

font_hashes=$(mktemp "${TMPDIR:-/tmp}/oxysol-macos-font-hashes.XXXXXX")
unrelated_font="/Library/Fonts/oxysol-ci-unrelated-$$.ttf"
pdir=""
cleanup() {
    rm -f "$font_hashes"
    sudo rm -f "$unrelated_font" 2>/dev/null || true
    if [ -n "$pdir" ]; then rm -rf "$pdir"; fi
}
trap cleanup EXIT INT TERM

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

printf '==> Checking reinstall replaces older font files\n'
: > "$font_hashes"
for path in $font_files; do
    sha=$(shasum -a 256 "$path" | awk '{ print $1 }')
    printf '%s\t%s\n' "$path" "$sha" >> "$font_hashes"
    printf 'older-font-placeholder' | sudo tee "$path" >/dev/null
done
sudo installer -pkg "$pkg" -target /
while IFS="$tab" read -r path expected_sha; do
    actual_sha=$(shasum -a 256 "$path" | awk '{ print $1 }')
    if [ "$actual_sha" != "$expected_sha" ]; then
        printf 'Font file not replaced on reinstall: %s\n' "$path" >&2
        exit 1
    fi
done < "$font_hashes"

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
    tar -xzf "$portable" -C "$pdir"
    pbin=$(find "$pdir" -type f -name oxysol | head -n 1)
    pmarker=$(find "$pdir" -type f -name oxysol.portable | head -n 1)
    pfont_script=$(find "$pdir" -type f -name fonts.sh | head -n 1)
    pfont_list=$(find "$pdir" -type f -name fonts.tsv | head -n 1)
    [ -n "$pbin" ] || { printf '%s\n' 'Portable archive is missing oxysol binary' >&2; exit 1; }
    [ -n "$pmarker" ] || { printf '%s\n' 'Portable archive is missing oxysol.portable marker' >&2; exit 1; }
    [ -n "$pfont_script" ] || { printf '%s\n' 'Portable archive is missing fonts.sh helper' >&2; exit 1; }
    [ -n "$pfont_list" ] || { printf '%s\n' 'Portable archive is missing fonts.tsv list' >&2; exit 1; }
    proot=$(dirname "$pbin")
    for rel in LICENSE fonts/OFL.txt fonts/NOTICE.md; do
        [ -f "$proot/$rel" ] || { printf 'Portable archive is missing %s\n' "$rel" >&2; exit 1; }
    done
    for path in $font_files; do
        f_file=$(basename "$path")
        [ -f "$proot/fonts/$f_file" ] || { printf 'Portable archive is missing font fonts/%s\n' "$f_file" >&2; exit 1; }
    done
    pver=$("$pbin" --version)
    printf '%s\n' "$pver"
    printf '%s\n' "$pver" | grep -F "$bare_version"
    rm -rf "$pdir"
    pdir=""
fi

printf '==> Uninstalling %s (manual removal; macOS pkg has no built-in uninstaller)\n' "$PKG_IDENTIFIER"
printf 'keep-unrelated-font' | sudo tee "$unrelated_font" >/dev/null
sudo pkgutil --forget "$PKG_IDENTIFIER"
for path in $installed_files; do
    sudo rm -f "$path"
done
sudo rmdir /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol 2>/dev/null || true

printf '==> Verifying nothing owned is left and unrelated font remains\n'
for path in $installed_files /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol; do
    if [ -e "$path" ]; then
        printf 'Leftover path after uninstall: %s\n' "$path" >&2
        exit 1
    fi
done
if [ ! -f "$unrelated_font" ]; then
    printf 'Unrelated font file was removed: %s\n' "$unrelated_font" >&2
    exit 1
fi
if pkgutil --pkgs | grep -Fx "$PKG_IDENTIFIER"; then
    printf 'Package receipt still present after forget: %s\n' "$PKG_IDENTIFIER" >&2
    exit 1
fi
printf 'PASS: %s verified cleanly\n' "$(basename "$pkg")"
