#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=${WICK_RUNS_ROOT:-/mnt/plexpool/uor-r4-corpus/runs}
client=${P4_WRITER_SOURCE:-$runs/private-4418-source-writer-client.Bn3bYQhg/source}
reader=$runs/codex-4416-source-entry-train-run-9QZKjAN3
stage=$(mktemp -d "$runs/private-4418-zero-writer-bundles.XXXXXXXX")
printf '%s\n' "$stage"
mkdir "$stage/source"
(
    cd "$client"
    sha256sum -c --strict "$here/source-closure.sha256" > "$stage/source-check.log"
    awk '{print $2}' "$here/source-closure.sha256" | tar -cf - -T - | tar -xf - -C "$stage/source"
)
cd "$stage/source"
chmod -R u+w .
mkdir -p crates/uor-r4-integer/examples
cp "$here/pack-zero.rs" crates/uor-r4-integer/examples/p4-source-writer-pack-zero.rs
RUSTFLAGS="--remap-path-prefix=$PWD=/uor-r4-4418-zero-packer" cargo build --target-dir "$stage/target" --locked --offline --no-default-features -p uor-r4-integer --features p4-source-writer-client --release --example p4-source-writer-pack-zero > "$stage/build.log" 2>&1
cd "$stage"
target/release/examples/p4-source-writer-pack-zero "$reader" bundles > bundle-receipt.json
sha256sum source/crates/uor-r4-integer/examples/p4-source-writer-pack-zero.rs \
    target/release/examples/p4-source-writer-pack-zero source-check.log build.log bundle-receipt.json \
    bundles/*.uorpw > members.sha256
sha256sum -c --strict --quiet members.sha256
