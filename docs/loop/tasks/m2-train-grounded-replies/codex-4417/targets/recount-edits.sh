#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=${WICK_RUNS_ROOT:-/mnt/plexpool/uor-r4-corpus/runs}
restored=${P4_RESTORED_SOURCE:-$runs/private-4416-source-operator.5XKluO5W/source}
stage=$(mktemp -d "$runs/codex-4417-edited-target-admission.XXXXXXXX")
printf '%s\n' "$stage"
(
    cd "$runs"
    sha256sum -c --strict "$here/edited-inputs.sha256" > "$stage/input-check.log"
)
(
    cd "$restored"
    sha256sum -c --strict "$here/tokenizer-source.sha256" > "$stage/tokenizer-source-check.log"
    awk '{print $2}' "$here/tokenizer-source.sha256" | tar -cf - -T - | tar -xf - -C "$stage"
)
cp -a "$here"/{Cargo.lock,Cargo.toml,edited-inputs.sha256,tokenizer-source.sha256,recount-edits.sh} "$stage/"
mkdir "$stage/src"
cp "$here/edited.rs" "$stage/src/main.rs"
cd "$stage"
RUSTFLAGS="--remap-path-prefix=$stage=/uor-r4-4417-edited-targets" cargo build --locked --offline --release > build.log 2>&1
target/release/p4-full-reply-admission \
    "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json" \
    "$runs/codex-4417-natural-qualified.sM1iN3Ie/roster.json" \
    "$runs/codex-4417-target-admission.QseX5tlg/proposed.targets.jsonl" \
    "$runs/codex-4417-natural-qualified.sM1iN3Ie/edited.json" \
    edited.targets.jsonl > edited-aggregate.json
sha256sum Cargo.toml Cargo.lock src/main.rs edited-inputs.sha256 tokenizer-source.sha256 \
    recount-edits.sh input-check.log tokenizer-source-check.log build.log \
    target/release/p4-full-reply-admission edited.targets.jsonl edited-aggregate.json > members.sha256
sha256sum -c --strict --quiet members.sha256
