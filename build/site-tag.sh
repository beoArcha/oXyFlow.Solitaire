#!/bin/sh
# Print the release tag the player site links to: the given tag, else the
# version of this tree when it is released, else the newest release.
# Usage: build/site-tag.sh <owner/repo> [tag]   (needs gh and cargo)
set -eu

# Report an error, as a workflow annotation when running in GitHub Actions.
fail() {
    if [ "${GITHUB_ACTIONS:-}" = "true" ]; then
        printf '::error::%s\n' "$1" >&2
    else
        printf '%s\n' "$1" >&2
    fi
}

if [ $# -lt 1 ]; then
    printf 'Usage: %s <owner/repo> [tag]\n' "$0" >&2
    exit 2
fi
repo="$1"
tag="${2:-}"

cd "$(dirname "$0")/.."
if [ -z "$tag" ]; then
    tree_tag=$(cargo xtask version --tag 2>/dev/null || true)
    if [ -n "$tree_tag" ] && gh release view "$tree_tag" --repo "$repo" --json tagName >/dev/null 2>&1; then
        tag="$tree_tag"
    fi
fi
if [ -z "$tag" ]; then
    tag=$(gh release list --repo "$repo" --exclude-drafts --limit 1 --json tagName --jq '.[0].tagName // empty' || true)
fi
if [ -z "$tag" ]; then
    fail "no release tag: no input, the tree's version is not released and no release exists"
    exit 1
fi
printf '%s\n' "$tag"
