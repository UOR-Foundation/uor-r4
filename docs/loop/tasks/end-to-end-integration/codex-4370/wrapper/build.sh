#!/bin/bash
set -euo pipefail
umask 077
if [[ $# != 2 ]]; then
    echo 'Usage: build.sh REPO NEW_STAGE' >&2
    exit 2
fi
root=$(git -C "$1" rev-parse --show-toplevel)
stage=$2
prior=13b5fb4e6ccfbe9eb3df8d74840433969d41dfd7
base=docs/loop/tasks/end-to-end-integration
own=$base/codex-4370/wrapper
old=$base/codex-4369/wrapper
mkdir -m700 "$stage"
git -C "$root" archive "$prior" -- "$old" "$base/codex-4364/train/opening.patch" \
    "$base/antigravity-5/butterfly-v3/src/cuda_backend.rs" crates/uor-r4-native-vector \
    third_party/cudarc-0.19.10 third_party/arrayref | tar -x -C "$stage"
mkdir -p "$stage/$own/src"
cp "$root/$own/src/"*.rs "$stage/$own/src/"
cp "$stage/$old/build.rs" "$stage/$own/"
cp "$stage/$old/src/stage.rs" "$stage/$own/src/"
for file in Cargo.toml Cargo.lock; do
    sed 's/guarded-paired-opening-update/paired-human-capacity/g' "$stage/$old/$file" > "$stage/$own/$file"
done
printf '%s\n' "$prior" > "$stage/PINNED_COMMIT"
