#!/bin/sh
set -eu

PKG_IDENTIFIER="com.oxyflow.oxysol"
COMPONENT_PKG_NAME="oxysol-component.pkg"

usage() {
    printf '%s\n' \
        'Usage: build/macos-package.sh --target <aarch64-apple-darwin> [--tag <tag>] [--with-portable] [--with-sbom] [--out-dir <dir>] [--skip-build]' >&2
    exit 1
}

target=""
tag=""
with_portable=0
with_sbom=0
out_dir="dist"
skip_build=0

while [ $# -gt 0 ]; do
    case "$1" in
        --target)
            [ $# -ge 2 ] || usage
            target="$2"
            shift 2
            ;;
        --tag)
            [ $# -ge 2 ] || usage
            tag="$2"
            shift 2
            ;;
        --with-portable)
            with_portable=1
            shift
            ;;
        --with-sbom)
            with_sbom=1
            shift
            ;;
        --out-dir)
            [ $# -ge 2 ] || usage
            out_dir="$2"
            shift 2
            ;;
        --skip-build)
            skip_build=1
            shift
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

case "$target" in
    aarch64-apple-darwin)
        ;;
    *)
        printf 'Unsupported macOS package target: %s\n' "$target" >&2
        usage
        ;;
esac

script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
repo_root=$(dirname "$script_dir")

missing=0
require_tool() {
    tool="$1"
    hint="$2"
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'Missing required tool: %s\n  Install: %s\n' "$tool" "$hint" >&2
        missing=1
    fi
}

require_tool cargo "Run build/install.sh --list (or install via https://rustup.rs)"
require_tool rustc "Run build/install.sh --list (or install via https://rustup.rs)"
require_tool cargo-about "cargo install cargo-about --version 0.9.3 --locked --features cli"
require_tool pkgbuild "Install Xcode Command Line Tools: xcode-select --install"
require_tool productbuild "Install Xcode Command Line Tools: xcode-select --install"
require_tool otool "Install Xcode Command Line Tools: xcode-select --install"
require_tool plutil "Built into macOS"
require_tool sips "Built into macOS"
require_tool iconutil "Built into macOS"
if [ "$with_portable" -eq 1 ]; then
    require_tool tar "Install via macOS system tools or Homebrew"
fi
if [ "$with_sbom" -eq 1 ]; then
    require_tool cargo-cyclonedx "cargo install cargo-cyclonedx --version 0.5.10 --locked"
fi
if [ "$missing" -ne 0 ]; then
    exit 1
fi

cd "$repo_root"

xtask() {
    cargo run --quiet -p xtask -- "$@"
}

if [ -z "$tag" ]; then
    tag=$(xtask version --tag)
fi
bare_version=${tag#v}

if [ "$skip_build" -eq 0 ]; then
    cargo build --release --locked --target "$target" -p oxysol
fi

mkdir -p "$out_dir"
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/oxysol-macos-pkg.XXXXXX")
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

stage="$work_dir/stage"
mkdir -p "$stage"
licenses_file="$stage/THIRD-PARTY-LICENSES.md"
xtask release licenses --target "$target" --out "$licenses_file"

file_manifest="$work_dir/files.tsv"
xtask release files --target "$target" > "$file_manifest"

tab=$(printf '\t')
while IFS="$tab" read -r src dst; do
    [ -n "$src" ] || continue
    if [ "$src" = "THIRD-PARTY-LICENSES.md" ]; then
        src="$licenses_file"
    fi
    if [ ! -f "$src" ]; then
        printf 'Missing required package file: %s\n' "$src" >&2
        exit 1
    fi
    dst_path="$stage/$dst"
    mkdir -p "$(dirname "$dst_path")"
    if [ "$src" != "$dst_path" ]; then
        cp "$src" "$dst_path"
    fi
done < "$file_manifest"

payload="$work_dir/payload"
app_contents="$payload/Applications/oXySol.app/Contents"
mkdir -p \
    "$app_contents/MacOS" \
    "$app_contents/Resources" \
    "$payload/usr/local/bin" \
    "$payload/usr/local/share/doc/oxysol/fonts" \
    "$payload/Library/Fonts"

cp "$stage/oxysol" "$payload/usr/local/bin/oxysol"
chmod 0755 "$payload/usr/local/bin/oxysol"

# Compiled arm64 Mach-O launcher avoids macOS running a script bundle under Rosetta.
rustc --edition=2024 -O --target "$target" -o "$app_contents/MacOS/oXySol" packaging/macos/launcher.rs
cp packaging/macos/launch-oxysol.command "$app_contents/Resources/launch-oxysol.command"
chmod 0755 "$app_contents/MacOS/oXySol" "$app_contents/Resources/launch-oxysol.command"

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

game_min_macos=$(macho_min_macos "$stage/oxysol")
launcher_min_macos=$(macho_min_macos "$app_contents/MacOS/oXySol")
if [ -z "$game_min_macos" ] || [ -z "$launcher_min_macos" ]; then
    printf 'Could not determine minimum macOS version from %s or %s\n' "$stage/oxysol" "$app_contents/MacOS/oXySol" >&2
    exit 1
fi
min_macos_version=$(version_max "$game_min_macos" "$launcher_min_macos")

sed \
    -e "s|\${OXYSOL_VERSION}|$bare_version|g" \
    -e "s|\${OXYSOL_MIN_MACOS}|$min_macos_version|g" \
    packaging/macos/Info.plist > "$app_contents/Info.plist"
chmod 0644 "$app_contents/Info.plist"
# shellcheck disable=SC2016 # match literal placeholder prefix
if grep -F '${' "$app_contents/Info.plist"; then
    printf '%s\n' 'Unexpanded placeholder left in rendered Info.plist' >&2
    exit 1
fi
plutil -lint "$app_contents/Info.plist"

icon_src="assets/icon/generated/oxysol-256.png"
if [ ! -f "$icon_src" ]; then
    printf 'Missing icon source: %s\n' "$icon_src" >&2
    exit 1
fi
iconset_dir="$work_dir/oXySol.iconset"
mkdir -p "$iconset_dir"
for spec in \
    "16:icon_16x16.png" \
    "32:icon_16x16@2x.png" \
    "32:icon_32x32.png" \
    "64:icon_32x32@2x.png" \
    "128:icon_128x128.png" \
    "256:icon_128x128@2x.png" \
    "256:icon_256x256.png" \
    "512:icon_256x256@2x.png" \
    "512:icon_512x512.png" \
    "1024:icon_512x512@2x.png"
do
    size=${spec%%:*}
    name=${spec#*:}
    sips -z "$size" "$size" "$icon_src" --out "$iconset_dir/$name" >/dev/null
done
iconutil -c icns "$iconset_dir" -o "$app_contents/Resources/oXySol.icns"
chmod 0644 "$app_contents/Resources/oXySol.icns"
cp "$stage/LICENSE" "$payload/usr/local/share/doc/oxysol/LICENSE"
cp "$stage/README.md" "$payload/usr/local/share/doc/oxysol/README.md"
cp "$stage/THIRD-PARTY-LICENSES.md" "$payload/usr/local/share/doc/oxysol/THIRD-PARTY-LICENSES.md"
cp "$stage/fonts/OFL.txt" "$payload/usr/local/share/doc/oxysol/fonts/OFL.txt"
cp "$stage/fonts/NOTICE.md" "$payload/usr/local/share/doc/oxysol/fonts/NOTICE.md"
chmod 0644 \
    "$payload/usr/local/share/doc/oxysol/LICENSE" \
    "$payload/usr/local/share/doc/oxysol/README.md" \
    "$payload/usr/local/share/doc/oxysol/THIRD-PARTY-LICENSES.md" \
    "$payload/usr/local/share/doc/oxysol/fonts/OFL.txt" \
    "$payload/usr/local/share/doc/oxysol/fonts/NOTICE.md"

cr=$(printf '\r')
font_count=0
line_no=0
while IFS= read -r raw || [ -n "$raw" ]; do
    line_no=$(( line_no + 1 ))
    line=${raw%"$cr"}
    case "$line" in
        ""|\#*) continue ;;
        "$tab"*|*"$tab"|*"$tab$tab"*)
            printf 'packaging/fonts/fonts.tsv:%s: expected 5 non-empty tab-separated columns.\n' "$line_no" >&2
            exit 1
            ;;
    esac
    IFS="$tab" read -r f_file f_family f_reg f_src f_arch f_extra <<EOF
$line
EOF
    if [ -n "${f_extra:-}" ] || [ -z "${f_file:-}" ] || [ -z "${f_family:-}" ] || [ -z "${f_reg:-}" ] || [ -z "${f_src:-}" ] || [ -z "${f_arch:-}" ]; then
        printf 'packaging/fonts/fonts.tsv:%s: expected 5 non-empty tab-separated columns.\n' "$line_no" >&2
        exit 1
    fi
    case "$f_file" in
        */*|*\\*|*..*|*:*)
            printf "packaging/fonts/fonts.tsv:%s: invalid font file name '%s'.\n" "$line_no" "$f_file" >&2
            exit 1
            ;;
    esac
    cp "$stage/$f_arch" "$payload/Library/Fonts/$f_file"
    chmod 0644 "$payload/Library/Fonts/$f_file"
    font_count=$(( font_count + 1 ))
done < packaging/fonts/fonts.tsv
if [ "$font_count" -eq 0 ]; then
    printf '%s\n' 'packaging/fonts/fonts.tsv: font list contains no entries.' >&2
    exit 1
fi

pkg_dir="$work_dir/pkgs"
resources_dir="$work_dir/resources"
mkdir -p "$pkg_dir" "$resources_dir"
cp "$stage/LICENSE" "$resources_dir/LICENSE"

plutil -lint packaging/macos/component.plist
pkgbuild \
    --root "$payload" \
    --component-plist packaging/macos/component.plist \
    --identifier "$PKG_IDENTIFIER" \
    --version "$bare_version" \
    --install-location "/" \
    "$pkg_dir/$COMPONENT_PKG_NAME"

rendered_dist="$work_dir/distribution.xml"
sed \
    -e "s|\${OXYSOL_VERSION}|$bare_version|g" \
    -e "s|\${COMPONENT_PKG}|$COMPONENT_PKG_NAME|g" \
    packaging/macos/distribution.xml > "$rendered_dist"
# shellcheck disable=SC2016 # match literal placeholder prefix
if grep -F '${' "$rendered_dist"; then
    printf '%s\n' 'Unexpanded placeholder left in rendered distribution.xml' >&2
    exit 1
fi

pkg_name=$(xtask release package-name --format pkg --target "$target" --version "$tag")
productbuild \
    --distribution "$rendered_dist" \
    --package-path "$pkg_dir" \
    --resources "$resources_dir" \
    "$out_dir/$pkg_name"
printf 'Wrote %s\n' "$out_dir/$pkg_name"

if [ "$with_portable" -eq 1 ]; then
    sbom_flag=""
    if [ "$with_sbom" -eq 1 ]; then
        sbom_flag="--with-sbom"
    fi
    sh build/portable.sh --target "$target" --tag "$tag" --skip-build $sbom_flag --out-dir "$out_dir"
elif [ "$with_sbom" -eq 1 ]; then
    xtask release sbom --target "$target" --version "$tag" --out-dir "$out_dir"
fi
