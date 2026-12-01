#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=${WICK_RUNS_ROOT:-/mnt/plexpool/uor-r4-corpus/runs}
restored=${P4_RESTORED_SOURCE:-$runs/private-4416-source-operator.5XKluO5W/source}
stage=$(mktemp -d "$runs/codex-4417-writer-target-admission.XXXXXXXX")
printf '%s\n' "$stage"
(
    cd "$runs"
    sha256sum -c --strict "$here/writer-inputs.sha256" > "$stage/input-check.log"
)
(
    cd "$restored"
    sha256sum -c --strict "$here/tokenizer-source.sha256" > "$stage/tokenizer-source-check.log"
    awk '{print $2}' "$here/tokenizer-source.sha256" | tar -cf - -T - | tar -xf - -C "$stage"
)
cp -a "$here"/{Cargo.lock,Cargo.toml,writer-inputs.sha256,tokenizer-source.sha256,recount-writer.sh} "$stage/"
mkdir "$stage/src"
cp "$here/writer.rs" "$stage/src/main.rs"
cd "$stage"
RUSTFLAGS="--remap-path-prefix=$stage=/uor-r4-4417-writer-targets" cargo build --locked --offline --release > build.log 2>&1
target/release/p4-full-reply-admission \
    "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json" \
    "$runs/codex-4417-target-admission.QseX5tlg/proposed.targets.jsonl" \
    "$runs/codex-4417-edited-target-admission.HtZVl9Y5/edited.targets.jsonl" \
    "$runs/codex-4417-invariant-final.zFTFSoGO/writer.json" \
    packet > writer-aggregate.json
sha256sum Cargo.toml Cargo.lock src/main.rs writer-inputs.sha256 tokenizer-source.sha256 \
    recount-writer.sh input-check.log tokenizer-source-check.log build.log \
    target/release/p4-full-reply-admission packet/*.jsonl writer-aggregate.json > members.sha256
sha256sum -c --strict --quiet members.sha256
