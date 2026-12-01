#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
base=/mnt/plexpool/uor-r4-corpus/runs/codex-learned-end-client.GAKeBqqx/src
stage=$(mktemp -d /mnt/plexpool/uor-r4-corpus/runs/private-question-span-client-restored.XXXXXXXX)
(cd "$base" && sha256sum --strict --status -c "$here/BASE.sha256")
cp -a "$base" "$stage/src"
cd "$stage/src"
git apply --check "$here/client.patch"
git apply "$here/client.patch"
sha256sum --strict --status -c "$here/SOURCE.sha256"
export RUSTFLAGS="--remap-path-prefix=$PWD=/uor-question-span-src"
cargo build --locked --offline --target-dir ../build --no-default-features \
    -p uor-r4-integer --features p4-source-writer-client --release --bin uor-chat
cd "$stage"
sha256sum --strict -c <(awk '$2=="build/release/uor-chat"' "$here/KEYS-AND-BINARY.sha256")
echo "$stage"
