#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=${WICK_RUNS_ROOT:-/mnt/plexpool/uor-r4-corpus/runs}
restored=${P4_RESTORED_SOURCE:-$runs/private-4416-source-operator.5XKluO5W/source}
stage=$(mktemp -d "$runs/codex-4417-target-admission.XXXXXXXX")
printf '%s\n' "$stage"

(
    cd "$runs"
    sha256sum -c --strict "$here/inputs.sha256" > "$stage/input-check.log"
)
(
    cd "$restored"
    sha256sum -c --strict "$here/tokenizer-source.sha256" > "$stage/tokenizer-source-check.log"
    awk '{print $2}' "$here/tokenizer-source.sha256" | tar -cf - -T - | tar -xf - -C "$stage"
)
cp -a "$here"/{Cargo.lock,Cargo.toml,src,inputs.sha256,tokenizer-source.sha256,recount.sh} "$stage/"
cd "$stage"
cargo test --locked --offline > host-tests.log 2>&1
RUSTFLAGS="--remap-path-prefix=$stage=/uor-r4-4417-targets" cargo build --locked --offline --release > build.log 2>&1
target/release/p4-full-reply-admission \
    "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json" \
    "$runs/codex-role-assertion-inventory.Ehjt53xb/slice-v1" \
    "$runs/codex-role-assertion-expansion.3WdbwMRs/slice-v1" \
    "$runs/20261127-codex-natural-reciprocal/custody-native-v2/native" \
    "$runs/codex-4417-natural-qualified.sM1iN3Ie" \
    proposed.targets.jsonl > aggregate.json
sha256sum Cargo.toml Cargo.lock src/main.rs inputs.sha256 tokenizer-source.sha256 recount.sh \
    input-check.log tokenizer-source-check.log host-tests.log build.log \
    target/release/p4-full-reply-admission proposed.targets.jsonl aggregate.json > members.sha256
sha256sum -c --strict --quiet members.sha256
