#!/bin/sh
set -eu

usage() {
    printf '%s\n' \
        'Usage: build/portable.sh --target <triple> [--tag <tag>] [--no-default-features] [--with-normal] [--with-sbom] [--out-dir <dir>] [--skip-build]' >&2
    exit 1
}

target=""
tag=""
no_default_features=0
with_normal=0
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
        --no-default-features)
            no_default_features=1
            shift
            ;;
        --with-normal)
            with_normal=1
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

[ -n "$target" ] || usage

script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
repo_root=$(dirname "$script_dir")
host_os=$(uname -s)

missing=0
require_tool() {
    tool="$1"
    hint="$2"
    if ! command -v "$tool" >/dev/null 2>&1; then
        printf 'Missing required tool: %s\n  Install: %s\n' "$tool" "$hint" >&2
        missing=1
    fi
}

check_host_for_target() {
    case "$target" in
        *-windows-*)
            printf 'Target %s cannot be built on %s.\n  Use Windows with: build/portable.ps1 -Target %s\n' "$target" "$host_os" "$target" >&2
            exit 1
            ;;
        *-apple-darwin)
            if [ "$host_os" != "Darwin" ]; then
                printf 'Target %s requires macOS (current OS: %s).\n  Run on macOS: sh build/portable.sh --target %s\n' "$target" "$host_os" "$target" >&2
                exit 1
            fi
            ;;
        *-unknown-freebsd)
            if [ "$host_os" != "FreeBSD" ]; then
                printf 'Target %s requires FreeBSD (current OS: %s).\n  Run on FreeBSD: sh build/portable.sh --target %s --no-default-features\n' "$target" "$host_os" "$target" >&2
                exit 1
            fi
            ;;
        *-unknown-linux-*)
            if [ "$host_os" != "Linux" ]; then
                printf 'Target %s requires Linux (current OS: %s).\n  Run on Linux: sh build/portable.sh --target %s\n' "$target" "$host_os" "$target" >&2
                exit 1
            fi
            ;;
        *)
            printf 'Unsupported target for portable.sh: %s\n' "$target" >&2
            exit 1
            ;;
    esac
}

if [ "$skip_build" -eq 0 ]; then
    check_host_for_target
fi

require_tool cargo "Run build/install.sh --list (or install via https://rustup.rs)"
require_tool cargo-about "cargo install cargo-about --version 0.9.3 --locked --features cli"
if [ "$with_sbom" -eq 1 ]; then
    require_tool cargo-cyclonedx "cargo install cargo-cyclonedx --version 0.5.10 --locked"
fi
if [ "$skip_build" -eq 0 ]; then
    case "$target" in
        *-unknown-linux-musl)
            require_tool musl-gcc "sudo apt-get install -y musl-tools (or musl-gcc on Fedora/openSUSE, musl on Arch)"
            ;;
        *-unknown-linux-gnu)
            if [ "$no_default_features" -eq 0 ]; then
                require_tool pkg-config "sudo apt-get install -y pkg-config libasound2-dev (or alsa-lib-devel on Fedora)"
            fi
            ;;
    esac
    if command -v rustup >/dev/null 2>&1; then
        if ! rustup target list --installed 2>/dev/null | grep -Fx "$target" >/dev/null 2>&1; then
            printf 'Missing Rust target: %s\n  Install: rustup target add %s\n' "$target" "$target" >&2
            missing=1
        fi
    fi
fi
case "$target" in
    *-windows-*)
        require_tool zip "Install with your package manager (for example: sudo apt-get install -y zip or brew install zip)"
        ;;
    *)
        require_tool tar "Install with your package manager (for example: sudo apt-get install -y tar or brew install gnu-tar)"
        ;;
esac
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

if [ "$skip_build" -eq 0 ]; then
    if [ "$no_default_features" -eq 1 ]; then
        cargo build --release --locked --no-default-features --target "$target" -p oxysol
    else
        cargo build --release --locked --target "$target" -p oxysol
    fi
fi

mkdir -p "$out_dir"
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/oxysol-portable.XXXXXX")
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT INT TERM

licenses_file="$work_dir/THIRD-PARTY-LICENSES.md"
if [ "$no_default_features" -eq 1 ]; then
    xtask release licenses --target "$target" --no-default-features --out "$licenses_file"
else
    xtask release licenses --target "$target" --out "$licenses_file"
fi

file_manifest="$work_dir/files.tsv"
xtask release files --target "$target" > "$file_manifest"

tab=$(printf '\t')
pack_one() {
    mode="$1"
    if [ "$mode" = "portable" ]; then
        stem=$(xtask release name --target "$target" --version "$tag" --portable --stem)
        archive=$(xtask release name --target "$target" --version "$tag" --portable)
    else
        stem=$(xtask release name --target "$target" --version "$tag" --stem)
        archive=$(xtask release name --target "$target" --version "$tag")
    fi

    stage="$work_dir/$stem"
    rm -rf "$stage"
    mkdir -p "$stage"

    while IFS="$tab" read -r src dst; do
        [ -n "$src" ] || continue
        if [ "$src" = "THIRD-PARTY-LICENSES.md" ]; then
            src="$licenses_file"
        fi
        if [ ! -f "$src" ]; then
            printf 'Missing required archive file: %s\n' "$src" >&2
            exit 1
        fi
        dst_path="$stage/$dst"
        mkdir -p "$(dirname "$dst_path")"
        cp "$src" "$dst_path"
    done < "$file_manifest"

    if [ "$mode" = "portable" ]; then
        xtask release portable-marker --target "$target" --out "$stage/oxysol.portable"
    fi

    out_path="$out_dir/$archive"
    rm -f "$out_path"
    case "$archive" in
        *.zip)
            abs_out=$(CDPATH='' cd "$out_dir" && pwd)/"$archive"
            (cd "$work_dir" && zip -q -r "$abs_out" "$stem")
            ;;
        *.tar.gz)
            tar -C "$work_dir" -czf "$out_path" "$stem"
            ;;
        *)
            printf 'Unsupported archive format: %s\n' "$archive" >&2
            exit 1
            ;;
    esac
    printf 'Wrote %s\n' "$out_path"
}

if [ "$with_normal" -eq 1 ]; then
    pack_one normal
fi
pack_one portable

if [ "$with_sbom" -eq 1 ]; then
    if [ "$no_default_features" -eq 1 ]; then
        xtask release sbom --target "$target" --version "$tag" --no-default-features --out-dir "$out_dir"
    else
        xtask release sbom --target "$target" --version "$tag" --out-dir "$out_dir"
    fi
fi
