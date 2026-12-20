#!/bin/sh
# Usage: release-notes.sh <version>
# Prints the section of CHANGELOG.md for that version; fails if it is missing or empty.
# The project root is $KSUI_ROOT, or the folder above this script.
set -eu

[ $# -eq 1 ] || { echo "usage: $0 <version>" >&2; exit 2; }
root=${KSUI_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}

notes=$(awk -v head="## [$1]" '/^## \[/ { on = index($0, head) == 1; next } on' "$root/CHANGELOG.md")
[ -n "$notes" ] || { echo "error: no notes for '$1' in CHANGELOG.md" >&2; exit 1; }
printf '%s\n' "$notes"
