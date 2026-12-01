#!/usr/bin/env bash
set -euo pipefail
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
out=${1:?new dataset directory}
[[ "$(hostname -s)" == wick && "$out" == "$runs/"* ]]
unit=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
prior="$runs/20261128-codex-4376-action-data.XfO8stsp/sealed/cases/cases.jsonl"
p="$runs/20261128-codex-grounded-margin/pairs/quac-train"
d="$p/gate/graph-first/target/release/deps"
tokenizer="$runs/20261128-codex-grounded-reset/inputs/tokenizer.json"
train="$p/train_v0.2.json"
stage=$(mktemp -d "$(dirname "$out")/build.XXXXXXXX")
printf '%s  %s\n' 6c452b092e7778d467ace08dd8df895ceec6406261cd57bf66ac338e8e66f5cf "$prior" |
    sha256sum --strict -c
printf '%s  %s\n' a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
    ff5cca5a2e4b4d1cb5b5ced68b9fce88394ef6d93117426d6d4baafbcc05c56a "$train" |
    sha256sum --strict -c
/usr/bin/rustc --edition 2024 -O -L "dependency=$d" \
    --extern "serde_json=$(ls "$d"/libserde_json-*.rlib)" \
    --extern "sha2=$(ls "$d"/libsha2-*.rlib)" \
    --extern "uor_r4_tokenizer=$(ls "$d"/libuor_r4_tokenizer-*.rlib)" \
    "$unit/materialize.rs" -o "$stage/materialize"
"$stage/materialize" "$prior" "$tokenizer" "$train" "$out"
(
    cd "$out/cases"
    find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --status -c members.sha256
)
(
    cd "$out"
    sha256sum gate.json cases/members.sha256 > members.sha256
    sha256sum --strict --status -c members.sha256
)
/usr/bin/rustc --edition 2024 -O -L "dependency=$d" \
    --extern "serde_json=$(ls "$d"/libserde_json-*.rlib)" \
    --extern "sha2=$(ls "$d"/libsha2-*.rlib)" \
    --extern "uor_r4_tokenizer=$(ls "$d"/libuor_r4_tokenizer-*.rlib)" \
    "$unit/verify-input.rs" -o "$stage/verify-input"
"$stage/verify-input" "$out" "${prior%/cases/cases.jsonl}" "$tokenizer" "$train"
