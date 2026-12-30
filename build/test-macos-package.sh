#!/bin/sh
set -eu

PKG_IDENTIFIER="com.oxyflow.oxysol"
APP_DIR="/Applications/oXySol.app"
APP_PLIST="$APP_DIR/Contents/Info.plist"
APP_EXEC="$APP_DIR/Contents/MacOS/oXySol"
APP_LAUNCHER="$APP_DIR/Contents/Resources/launch-oxysol.command"
APP_ICON="$APP_DIR/Contents/Resources/oXySol.icns"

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

printf '==> Checking %s bundle, Info.plist, icon, and start command\n' "$APP_DIR"
[ -d "$APP_DIR" ] || { printf 'Missing app bundle: %s\n' "$APP_DIR" >&2; exit 1; }
[ -f "$APP_PLIST" ] || { printf 'Missing Info.plist: %s\n' "$APP_PLIST" >&2; exit 1; }
[ -x "$APP_EXEC" ] || { printf 'Missing executable app launcher: %s\n' "$APP_EXEC" >&2; exit 1; }
[ -x "$APP_LAUNCHER" ] || { printf 'Missing executable Terminal command: %s\n' "$APP_LAUNCHER" >&2; exit 1; }
[ -s "$APP_ICON" ] || { printf 'Missing or empty app icon: %s\n' "$APP_ICON" >&2; exit 1; }

plutil -lint "$APP_PLIST"
check_plist_key() {
    key="$1"
    expected="$2"
    actual=$(plutil -extract "$key" raw -o - "$APP_PLIST")
    if [ "$actual" != "$expected" ]; then
        printf 'Info.plist %s mismatch: expected %s, got %s\n' "$key" "$expected" "$actual" >&2
        exit 1
    fi
}
macho_min_macos() {
    otool -l "$1" | awk '
        $1 == "cmd" { in_build = ($2 == "LC_BUILD_VERSION"); in_min = ($2 == "LC_VERSION_MIN_MACOSX"); is_macos = 0 }
        in_build && $1 == "platform" { is_macos = ($2 == "MACOS" || $2 == "1") }
        in_build && is_macos && $1 == "minos" { print $2; found = 1; exit }
        in_min && $1 == "version" { print $2; found = 1; exit }
        END { if (!found) exit 1 }
    '
}

version_max() {
    awk -v a="$1" -v b="$2" '
        BEGIN {
            na = split(a, pa, ".")
            nb = split(b, pb, ".")
            n = (na > nb) ? na : nb
            for (i = 1; i <= n; i++) {
                va = (i <= na) ? pa[i] + 0 : 0
                vb = (i <= nb) ? pb[i] + 0 : 0
                if (va > vb) { print a; exit }
                if (vb > va) { print b; exit }
            }
            print a
        }
    '
}

game_min_macos=$(macho_min_macos /usr/local/bin/oxysol)
launcher_min_macos=$(macho_min_macos "$APP_EXEC")
expected_min_macos=$(version_max "$game_min_macos" "$launcher_min_macos")
check_plist_key CFBundleIdentifier "$PKG_IDENTIFIER"
check_plist_key CFBundleExecutable "oXySol"
check_plist_key CFBundleIconFile "oXySol"
check_plist_key CFBundleShortVersionString "$bare_version"
check_plist_key CFBundleVersion "$bare_version"
check_plist_key LSMinimumSystemVersion "$expected_min_macos"

icon_format=$(sips -g format "$APP_ICON" | awk '/format:/ { print $2 }')
if [ "$icon_format" != "icns" ]; then
    printf 'Unexpected icon format for %s: %s\n' "$APP_ICON" "$icon_format" >&2
    exit 1
fi

launcher_archs=$(lipo -archs "$APP_EXEC")
if [ "$launcher_archs" != "arm64" ]; then
    printf 'Expected arm64 launcher binary, got: %s\n' "$launcher_archs" >&2
    exit 1
fi
launcher_sig=$(codesign -dv --verbose=2 "$APP_EXEC" 2>&1)
printf '%s\n' "$launcher_sig"
printf '%s\n' "$launcher_sig" | grep -F 'Signature=adhoc'

sh -n "$APP_LAUNCHER"
grep -F '/usr/local/bin/oxysol' "$APP_LAUNCHER" >/dev/null || { printf 'Terminal launcher does not point to /usr/local/bin/oxysol: %s\n' "$APP_LAUNCHER" >&2; exit 1; }
printf '%s\n' 'Note: automated test does not open a Terminal window or inspect the icon visually.'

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
sudo rm -rf "$APP_DIR"
for path in $installed_files; do
    sudo rm -f "$path"
done
sudo rmdir /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol 2>/dev/null || true

printf '==> Verifying nothing owned is left and unrelated font remains\n'
for path in "$APP_DIR" $installed_files /usr/local/share/doc/oxysol/fonts /usr/local/share/doc/oxysol; do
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
