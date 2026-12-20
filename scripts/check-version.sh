#!/bin/sh
# Usage: check-version.sh [tag]
# Fails unless every mention of the version matches Cargo.toml and, with a tag, the tag is v<VERSION>.
# The project root is $KSUI_ROOT, or the folder above this script.
set -eu

root=${KSUI_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}
tag=${1-}

# First `version = "…"` after the given line of a file.
version_after() { # file pattern
    sed -n "/$2/,\$ s/^version = \"\\(.*\\)\"\$/\\1/p" "$1" | head -n 1
}

cargo=$(version_after "$root/Cargo.toml" '^\[package\]')
[ -n "$cargo" ] || { echo "error: no version in Cargo.toml" >&2; exit 1; }

readme=$(sed -n 's/^Latest version: \*\*\([^*]*\)\*\*.*/\1/p' "$root/README.md" | head -n 1)
changelog=$(sed -n 's/^## \[\([^]]*\)\].*/\1/p' "$root/CHANGELOG.md" | grep -vx Unreleased | head -n 1 || true)
metainfo=$(sed -n 's/.*<release version="\([^"]*\)".*/\1/p' "$root"/resources/*.metainfo.xml | head -n 1)
lock=$(version_after "$root/Cargo.lock" '^name = "kernelstub-ui"$')

fail=0
for pair in "README.md:$readme" "CHANGELOG.md:$changelog" "metainfo release:$metainfo" "Cargo.lock:$lock"; do
    if [ "${pair#*:}" != "$cargo" ]; then
        echo "error: ${pair%%:*} has version '${pair#*:}' but Cargo.toml has '$cargo'" >&2
        fail=1
    fi
done
if [ -n "$tag" ] && [ "$tag" != "v$cargo" ]; then
    echo "error: tag '$tag' must be exactly 'v$cargo'" >&2
    fail=1
fi
[ "$fail" -eq 0 ] || exit 1
echo "version $cargo is consistent"
