#!/bin/sh
# Usage: package.sh <out dir>
# Packages a finished release build (`cargo build --release --locked`) into
# kernelstub-ui-<version>-<arch>-linux.tar.gz plus a .sha256 file in <out dir>.
# Reads $KSUI_ROOT (project root, default: the folder above this script) and
# $CARGO_TARGET_DIR (default: target). The tar mtime is $SOURCE_DATE_EPOCH or the commit date.
set -eu
umask 022

[ $# -eq 1 ] || { echo "usage: $0 <out dir>" >&2; exit 2; }
root=${KSUI_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}
mkdir -p "$1"
out=$(cd "$1" && pwd)

version=$(sed -n '/^\[package\]/,$ s/^version = "\(.*\)"$/\1/p' "$root/Cargo.toml" | head -n 1)
[ -n "$version" ] || { echo "error: no version in Cargo.toml" >&2; exit 1; }
arch=$(rustc -vV 2>/dev/null | sed -n 's/^host: \([^-]*\)-.*/\1/p') || true
[ -n "${arch:-}" ] || arch=$(uname -m)
epoch=${SOURCE_DATE_EPOCH:-$(git -C "$root" log -1 --format=%ct 2>/dev/null || true)}
[ -n "$epoch" ] || { echo "error: set SOURCE_DATE_EPOCH (no commit date found)" >&2; exit 1; }

name=kernelstub-ui-$version-$arch-linux
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

make -s -C "$root" install DESTDIR="$tmp/$name" PREFIX=/usr

id=io.github.ksysctl.KernelstubUi
missing=0
for f in usr/bin/kernelstub-ui \
    usr/share/applications/$id.desktop \
    usr/share/metainfo/$id.metainfo.xml \
    usr/share/icons/hicolor/scalable/apps/$id.svg \
    usr/share/licenses/kernelstub-ui/LICENSE; do
    [ -f "$tmp/$name/$f" ] || { echo "error: missing from the package: $f" >&2; missing=1; }
done
[ "$missing" -eq 0 ] || exit 1
[ -x "$tmp/$name/usr/bin/kernelstub-ui" ] || { echo "error: usr/bin/kernelstub-ui is not executable" >&2; exit 1; }

# Build in $tmp so a failed tar or gzip leaves nothing in the output folder.
tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$epoch" -C "$tmp" -cf "$tmp/$name.tar" "$name"
gzip -n <"$tmp/$name.tar" >"$tmp/$name.tar.gz"
(cd "$tmp" && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
rm -f "$out/$name.tar.gz.sha256"
mv "$tmp/$name.tar.gz" "$tmp/$name.tar.gz.sha256" "$out/"
echo "$out/$name.tar.gz"
