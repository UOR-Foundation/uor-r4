#!/bin/sh
# Assemble the research-only dependency from the exact source tree recorded at registration.
set -eu
unit=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
repo=$(git -C "$unit" rev-parse --show-toplevel)
tree=0a5f10fda40e84163b06dcb188bd6db7fc9afb3d
target="$unit/latch/target"
dest="$target/native-vector"
mkdir -p "$target"
stage=$(mktemp -d "$target/latch-prep.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
git -C "$repo" archive -o "$stage/source.tar" "$tree"
mkdir "$stage/native-vector"
tar -xf "$stage/source.tar" -C "$stage/native-vector"
(cd "$stage/native-vector" && patch -s -F0 -p1 < "$unit/native-overlay.patch")
if test -e "$dest"; then
    diff -qr "$stage/native-vector" "$dest"
else
    mv "$stage/native-vector" "$dest"
fi
printf 'Prepared native-vector tree %s in %s\n' "$tree" "$dest"
