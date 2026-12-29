#!/bin/sh
set -eu

NFPM_VERSION="2.49.2"
NFPM_SHA256_X86_64="494554fc9105c0bcea5c5e8e6cb9b4ac155ff5b22f27501c9e9e8d8803ca1c15"
NFPM_SHA256_ARM64="c8fbda66464c76d0dff238ac6edbca5d818c14b333a10611f7dd9a492b7cefde"

usage() {
    printf '%s\n' \
        'Usage: build/linux-package.sh --target <x86_64-unknown-linux-gnu|aarch64-unknown-linux-gnu> [--tag <tag>] [--with-sbom] [--out-dir <dir>] [--skip-build] [--nfpm <path>]' >&2
    exit 1
}

target=""
tag=""
with_sbom=0
out_dir="dist"
skip_build=0
nfpm_bin=""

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
        --nfpm)
            [ $# -ge 2 ] || usage
            nfpm_bin="$2"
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

case "$target" in
    x86_64-unknown-linux-gnu)
        goarch="amd64"
        ;;
    aarch64-unknown-linux-gnu)
        goarch="arm64"
        ;;
    *)
        printf 'Unsupported Linux package target: %s\n' "$target" >&2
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
require_tool cargo-about "cargo install cargo-about --version 0.9.3 --locked --features cli"
require_tool pkg-config "Install with your package manager (for example: sudo apt-get install -y pkg-config)"
require_tool tar "Install with your package manager (for example: sudo apt-get install -y tar)"
if [ "$with_sbom" -eq 1 ]; then
    require_tool cargo-cyclonedx "cargo install cargo-cyclonedx --version 0.5.10 --locked"
fi
if [ -z "$nfpm_bin" ] && ! command -v nfpm >/dev/null 2>&1; then
    require_tool curl "Install with your package manager (for example: sudo apt-get install -y curl)"
    require_tool sha256sum "Install coreutils (for example: sudo apt-get install -y coreutils)"
fi
if command -v pkg-config >/dev/null 2>&1 && ! pkg-config --exists alsa; then
    printf '%s\n' 'Missing required library: alsa (ALSA development headers)' >&2
    printf '%s\n' '  Install: sudo apt-get install -y libasound2-dev (or dnf install -y alsa-lib-devel)' >&2
    missing=1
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
pkg_version=${tag#v}

if [ "$skip_build" -eq 0 ]; then
    cargo build --release --locked --target "$target" -p oxysol
fi

mkdir -p "$out_dir"
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/oxysol-linux-pkg.XXXXXX")
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

if [ -z "$nfpm_bin" ]; then
    if command -v nfpm >/dev/null 2>&1; then
        nfpm_bin=$(command -v nfpm)
    else
        host_arch=$(uname -m)
        case "$host_arch" in
            x86_64)
                nfpm_arch="x86_64"
                nfpm_sha256="$NFPM_SHA256_X86_64"
                ;;
            aarch64|arm64)
                nfpm_arch="arm64"
                nfpm_sha256="$NFPM_SHA256_ARM64"
                ;;
            *)
                printf 'Unsupported host architecture for nFPM download: %s\n' "$host_arch" >&2
                exit 1
                ;;
        esac
        nfpm_dir="$work_dir/nfpm"
        mkdir -p "$nfpm_dir"
        nfpm_tar="$nfpm_dir/nfpm.tar.gz"
        nfpm_url="https://github.com/goreleaser/nfpm/releases/download/v${NFPM_VERSION}/nfpm_${NFPM_VERSION}_Linux_${nfpm_arch}.tar.gz"
        curl -fsSL -o "$nfpm_tar" "$nfpm_url"
        printf '%s  %s\n' "$nfpm_sha256" "$nfpm_tar" | sha256sum -c -
        tar -xzf "$nfpm_tar" -C "$nfpm_dir" nfpm
        nfpm_bin="$nfpm_dir/nfpm"
    fi
fi

if [ ! -x "$nfpm_bin" ]; then
    printf 'nFPM binary is not executable: %s\n' "$nfpm_bin" >&2
    exit 1
fi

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

deb_name=$(xtask release package-name --format deb --target "$target" --version "$tag")
rpm_name=$(xtask release package-name --format rpm --target "$target" --version "$tag")

font_contents="$work_dir/font-contents.yaml"
cr=$(printf '\r')
font_count=0
line_no=0
: > "$font_contents"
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
    # shellcheck disable=SC2016 # literal placeholder expanded by sed below
    printf '  - src: ${STAGE_DIR}/%s\n    dst: /usr/share/fonts/truetype/oxysol/%s\n    file_info:\n      mode: 0644\n' "$f_arch" "$f_file" >> "$font_contents"
    font_count=$(( font_count + 1 ))
done < packaging/fonts/fonts.tsv
if [ "$font_count" -eq 0 ]; then
    printf '%s\n' 'packaging/fonts/fonts.tsv: font list contains no entries.' >&2
    exit 1
fi

rendered_nfpm="$work_dir/nfpm.yaml"
awk -v fonts_file="$font_contents" '
    $0 == "${FONT_CONTENTS}" {
        while ((getline line < fonts_file) > 0) print line
        close(fonts_file)
        next
    }
    { print }
' packaging/linux/nfpm.yaml | sed \
    -e "s|\${GOARCH}|$goarch|g" \
    -e "s|\${OXYSOL_VERSION}|$pkg_version|g" \
    -e "s|\${STAGE_DIR}|$stage|g" > "$rendered_nfpm"
# shellcheck disable=SC2016 # match literal placeholder prefix
if grep -F '${' "$rendered_nfpm"; then
    printf '%s\n' 'Unexpanded placeholder left in rendered nfpm.yaml' >&2
    exit 1
fi

"$nfpm_bin" package --config "$rendered_nfpm" --packager deb --target "$out_dir/$deb_name"
printf 'Wrote %s\n' "$out_dir/$deb_name"

"$nfpm_bin" package --config "$rendered_nfpm" --packager rpm --target "$out_dir/$rpm_name"
printf 'Wrote %s\n' "$out_dir/$rpm_name"

if [ "$with_sbom" -eq 1 ]; then
    xtask release sbom --target "$target" --version "$tag" --out-dir "$out_dir"
fi
