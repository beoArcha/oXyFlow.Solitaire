#!/bin/sh
# Insert the release tag and its link into every page of the player site, and
# fail if any placeholder is left. Changes docs/site/src in place.
# Usage: build/site-pages.sh <owner/repo> <tag>
set -eu

# Report an error, as a workflow annotation when running in GitHub Actions.
fail() {
    if [ "${GITHUB_ACTIONS:-}" = "true" ]; then
        printf '::error::%s\n' "$1" >&2
    else
        printf '%s\n' "$1" >&2
    fi
}

if [ $# -ne 2 ]; then
    printf 'Usage: %s <owner/repo> <tag>\n' "$0" >&2
    exit 2
fi
repo="$1"
tag="$2"

cd "$(dirname "$0")/.."
find docs/site/src -name '*.md' -exec sed -i.bak \
    -e "s|{{VERSION}}|$tag|g" \
    -e "s|{{RELEASE_URL}}|https://github.com/$repo/releases/tag/$tag|g" {} +
find docs/site/src -name '*.md.bak' -exec rm -f {} +
if grep -rn '{{' docs/site/src --include='*.md'; then
    fail "a placeholder was left in the site pages"
    exit 1
fi
