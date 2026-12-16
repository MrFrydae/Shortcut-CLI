#!/usr/bin/env sh
set -eu

url="https://developer.shortcut.com/api/rest/v3/shortcut.openapi.json"
out="spec/shortcut.openapi.json"

# Keep the working spec intact if the download or validation fails.
tmp=$(mktemp -d "spec/.refresh.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
curl -fsSL "$url" -o "$tmp/download.json"
jq -e 'select(.openapi and .paths and .components.schemas)' "$tmp/download.json" > "$tmp/spec.json"
mv "$tmp/spec.json" "$out"

echo "Wrote $out"
