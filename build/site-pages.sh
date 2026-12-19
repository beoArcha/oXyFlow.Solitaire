#!/bin/sh
# Insert the release tag and its link into every page of the player site, and
# fail if any placeholder is left. Changes docs/site/src in place.
# Usage: build/site-pages.sh <owner/repo> <tag>
set -eu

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
    printf '%s\n' "a placeholder was left in the site pages" >&2
    exit 1
fi
