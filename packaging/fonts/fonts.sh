#!/bin/sh
set -eu

usage() {
    cat <<'EOF'
Usage: fonts.sh [install | remove] [--yes] [--dest <dir>] [--no-cache] [--help]

Installs, updates, or removes oXySol fonts for the current user (no administrator rights).
Asks before changing anything unless --yes is given.
EOF
}

action=""
assume_yes=0
dest_dir=""
no_cache=0

while [ $# -gt 0 ]; do
    case "$1" in
        install|remove)
            if [ -n "$action" ]; then
                printf 'Only one action may be given.\n' >&2
                exit 1
            fi
            action="$1"
            shift
            ;;
        --yes|-y)
            assume_yes=1
            shift
            ;;
        --dest)
            [ $# -ge 2 ] || { usage >&2; exit 1; }
            dest_dir="$2"
            shift 2
            ;;
        --no-cache)
            no_cache=1
            shift
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        *)
            printf 'Unknown argument: %s\n' "$1" >&2
            usage >&2
            exit 1
            ;;
    esac
done

script_dir=$(CDPATH='' cd "$(dirname "$0")" && pwd)
host_os=$(uname -s)
cr=$(printf '\r')
tab=$(printf '\t')

if [ -z "$action" ]; then
    if [ -t 0 ]; then
        printf 'oXySol font helper (current user only, no administrator rights).\n'
        printf 'Choose action: [I]nstall / [R]emove / [Q]uit: '
        IFS= read -r choice || choice=""
        case "${choice%"$cr"}" in
            i|I|install|INSTALL) action="install" ;;
            r|R|remove|REMOVE) action="remove" ;;
            *) exit 0 ;;
        esac
    else
        usage
        exit 0
    fi
fi

archive_manifest="$script_dir/fonts/fonts.tsv"
repo_manifest="$script_dir/fonts.tsv"
if [ -f "$archive_manifest" ]; then
    manifest_path="$archive_manifest"
    base_dir="$script_dir"
    layout="archive"
elif [ -f "$repo_manifest" ]; then
    manifest_path="$repo_manifest"
    base_dir=$(CDPATH='' cd "$script_dir/../.." && pwd)
    layout="source"
else
    printf 'Font list not found: %s (or %s)\n' "$archive_manifest" "$repo_manifest" >&2
    exit 1
fi
if [ -z "$dest_dir" ]; then
    if [ "$host_os" = "Darwin" ]; then
        dest_dir="$HOME/Library/Fonts"
    else
        dest_dir="${XDG_DATA_HOME:-$HOME/.local/share}/fonts/oxysol"
    fi
fi

entries_file=$(mktemp "${TMPDIR:-/tmp}/oxysol-fonts.XXXXXX")
plan_file=""
cleanup() {
    rm -f "$entries_file" "$plan_file"
}
trap cleanup EXIT
trap 'cleanup; exit 130' INT
trap 'cleanup; exit 143' TERM

load_manifest() {
    line_no=0
    count=0
    : > "$entries_file"
    while IFS= read -r raw || [ -n "$raw" ]; do
        line_no=$(( line_no + 1 ))
        line=${raw%"$cr"}
        case "$line" in
            ""|\#*) continue ;;
            "$tab"*|*"$tab"|*"$tab$tab"*)
                printf '%s:%s: expected 5 non-empty tab-separated columns.\n' "$manifest_path" "$line_no" >&2
                exit 1
                ;;
        esac
        IFS="$tab" read -r f_file f_family _reg f_src f_arch f_extra <<EOF
$line
EOF
        if [ -n "${f_extra:-}" ] || [ -z "${f_file:-}" ] || [ -z "${f_family:-}" ] || [ -z "${f_src:-}" ] || [ -z "${f_arch:-}" ]; then
            printf '%s:%s: expected 5 non-empty tab-separated columns.\n' "$manifest_path" "$line_no" >&2
            exit 1
        fi
        case "$f_file" in
            */*|*\\*|*..*|*:*)
                printf "%s:%s: invalid font file name '%s'.\n" "$manifest_path" "$line_no" "$f_file" >&2
                exit 1
                ;;
        esac
        if [ "$layout" = "archive" ]; then
            rel_path="$f_arch"
        else
            rel_path="$f_src"
        fi
        printf '%s\t%s\t%s\n' "$f_file" "$f_family" "$base_dir/$rel_path" >> "$entries_file"
        count=$(( count + 1 ))
    done < "$manifest_path"
    if [ "$count" -eq 0 ]; then
        printf '%s: font list contains no entries.\n' "$manifest_path" >&2
        exit 1
    fi
}

confirm_proceed() {
    [ "$assume_yes" -eq 1 ] && return 0
    printf 'Proceed? [y/N]: '
    IFS= read -r answer || answer=""
    case "${answer%"$cr"}" in
        y|Y|yes|YES|Yes) return 0 ;;
        *) return 1 ;;
    esac
}

refresh_cache() {
    if [ "$no_cache" -eq 1 ] || [ "$host_os" = "Darwin" ]; then return 0; fi
    if command -v fc-cache >/dev/null 2>&1; then
        fc-cache -f "$dest_dir" >/dev/null 2>&1 || printf 'Warning: fc-cache failed for %s.\n' "$dest_dir"
    fi
}

do_install() {
    plan_file=$(mktemp "${TMPDIR:-/tmp}/oxysol-fonts-plan.XXXXXX")
    pending=0
    while IFS="$tab" read -r f_file f_family src_path; do
        if [ ! -f "$src_path" ]; then
            printf 'Missing font file: %s\n' "$src_path" >&2
            exit 1
        fi
        dst_path="$dest_dir/$f_file"
        if [ ! -f "$dst_path" ]; then
            printf 'install\t%s\t%s\t%s\tinstall (%s)\n' "$f_file" "$f_family" "$src_path" "$f_file" >> "$plan_file"
            pending=$(( pending + 1 ))
        elif cmp -s "$src_path" "$dst_path"; then
            printf 'skip\t%s\t%s\t%s\talready up to date\n' "$f_file" "$f_family" "$src_path" >> "$plan_file"
        else
            printf 'update\t%s\t%s\t%s\treplace (%s)\n' "$f_file" "$f_family" "$src_path" "$f_file" >> "$plan_file"
            pending=$(( pending + 1 ))
        fi
    done < "$entries_file"

    printf 'This will install or update oXySol fonts for the current user (no administrator rights):\n'
    printf '  Folder: %s\n' "$dest_dir"
    while IFS="$tab" read -r _op _file f_family _src detail; do
        printf '  - %s: %s\n' "$f_family" "$detail"
    done < "$plan_file"

    if [ "$pending" -eq 0 ]; then
        printf 'Nothing to change.\n'
        return 0
    fi
    if ! confirm_proceed; then
        printf 'Cancelled. No changes were made.\n'
        return 0
    fi

    mkdir -p "$dest_dir"
    failed=0
    changed=0
    while IFS="$tab" read -r op f_file f_family src_path _detail; do
        if [ "$op" = "skip" ]; then continue; fi
        dst_path="$dest_dir/$f_file"
        tmp_path="$dest_dir/.${f_file}.tmp.$$"
        if cp "$src_path" "$tmp_path" 2>/dev/null && mv -f "$tmp_path" "$dst_path" 2>/dev/null; then
            printf 'Installed %s -> %s\n' "$f_family" "$dst_path"
            changed=1
        else
            rm -f "$tmp_path" 2>/dev/null || true
            printf 'Could not write %s: it appears to be in use or not writable. No forced overwrite was attempted.\n' "$f_file"
            failed=$(( failed + 1 ))
        fi
    done < "$plan_file"

    if [ "$changed" -eq 1 ]; then refresh_cache; fi
    if [ "$failed" -gt 0 ]; then return 1; fi
    printf 'Done. Restart your terminal if needed to see the fonts.\n'
}

do_remove() {
    plan_file=$(mktemp "${TMPDIR:-/tmp}/oxysol-fonts-rm.XXXXXX")
    found=0
    while IFS="$tab" read -r f_file f_family _src; do
        if [ -f "$dest_dir/$f_file" ] || [ -L "$dest_dir/$f_file" ]; then
            printf '%s\t%s\n' "$f_file" "$f_family" >> "$plan_file"
            found=$(( found + 1 ))
        fi
    done < "$entries_file"

    printf 'This will remove only the listed oXySol fonts for the current user (no administrator rights):\n'
    printf '  Folder: %s\n' "$dest_dir"
    if [ "$found" -eq 0 ]; then
        printf 'None of the oXySol fonts are installed. Nothing to change.\n'
        return 0
    fi
    while IFS="$tab" read -r f_file f_family; do
        printf '  - %s (%s): remove file\n' "$f_family" "$f_file"
    done < "$plan_file"
    if ! confirm_proceed; then
        printf 'Cancelled. No changes were made.\n'
        return 0
    fi

    failed=0
    removed=0
    while IFS="$tab" read -r f_file f_family; do
        if rm "$dest_dir/$f_file" 2>/dev/null; then
            printf 'Removed %s.\n' "$f_family"
            removed=1
        else
            printf 'Could not remove %s: it appears to be in use or not writable. No forced removal was attempted.\n' "$f_file"
            failed=$(( failed + 1 ))
        fi
    done < "$plan_file"

    if [ "$removed" -eq 1 ]; then
        if [ "$(basename "$dest_dir")" = "oxysol" ]; then rmdir "$dest_dir" 2>/dev/null || true; fi
        refresh_cache
    fi
    if [ "$failed" -gt 0 ]; then return 1; fi
    printf 'Done.\n'
}

load_manifest
if [ "$action" = "install" ]; then
    do_install
else
    do_remove
fi
