#!/bin/bash
set -euo pipefail
umask 077
[[ $# == 2 ]] || { echo 'Usage: build.sh REPO NEW_STAGE' >&2; exit 2; }
repo=$(git -C "$1" rev-parse --show-toplevel)
stage=$(mkdir -m700 "$2" && cd "$2" && pwd)
prior=13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7
capacity=b297baf073fb7d02e4ee7a1cbb5101ec5f95ba1f
base=docs/loop/tasks/end-to-end-integration
old=$base/codex-4369/wrapper
own=$base/codex-4371/trainer
git -C "$repo" archive "$prior" -- "$old" "$base/codex-4364/train/opening.patch" \
    "$base/antigravity-5/butterfly-v3/src/cuda_backend.rs" crates/uor-r4-native-vector \
    third_party/cudarc-0.19.10 third_party/arrayref | tar -x -C "$stage"
mkdir -p "$stage/$own/src"
cp "$repo/$own/src/"*.rs "$stage/$own/src/"
cp "$stage/$old/build.rs" "$stage/$own/"
cp "$stage/$old/src/stage.rs" "$stage/$own/src/"
for file in Cargo.toml Cargo.lock; do
    sed 's/guarded-paired-opening-update/matched-human-train/g' "$stage/$old/$file" > "$stage/$own/$file"
done
git -C "$repo" show "$capacity:$base/codex-4370/wrapper/src/capacity.rs" |
    sed -n '/^fn witness(/,/^pub(crate) fn run(/p' | sed '$d' > "$stage/$own/src/witness_body.rs"
(cd "$stage/$own/src"; patch --fuzz=0 -p1 < "$repo/$own/reuse.patch")
printf '%s\n' "$prior" "$capacity" > "$stage/PINNED_COMMITS"
