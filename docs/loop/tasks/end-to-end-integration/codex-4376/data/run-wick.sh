#!/usr/bin/env bash
set -euo pipefail
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
review=$(realpath "${1:?JSON file with human-rejected turn digests}")
out=${2:?new dataset directory}
[[ "$(hostname -s)" == wick && "$out" == "$runs/"* ]]
unit=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
prior="$(dirname "$(dirname "$unit")")/codex-4375"
p="$runs/20261128-codex-grounded-margin/pairs/quac-train"
d="$p/gate/graph-first/target/release/deps"
c="$runs/20261128-codex-4375-census.4cNcNWJR"
stage=$(mktemp -d "$(dirname "$out")/build.XXXXXXXX")
mkdir -p "$stage/codex-4375/supply-next" "$stage/codex-4376/data"
cp "$prior/quac-release-census.rs" "$stage/codex-4375/"
cp "$prior/supply-next/census.rs" "$stage/codex-4375/supply-next/"
cp "$unit/materialize.rs" "$stage/codex-4376/data/"
(
    cd "$stage/codex-4375"
    sha256sum --strict -c <<'PINS'
2d95af9893497029e4e3aa3622d7df46c49edb7cfb9d1f52fe3b7c8c2c1c7e8b  quac-release-census.rs
572b6d9e04ff7476f7fac135e8defac307309182c4abf338245004ead15dfd92  supply-next/census.rs
PINS
)
patch --batch --fuzz=0 "$stage/codex-4375/supply-next/census.rs" "$unit/supply-candidate-hook.patch"
bin="$stage/materialize"
/usr/bin/rustc --edition 2024 -O -L "dependency=$d" \
    --extern "serde_json=$(ls "$d"/libserde_json-*.rlib)" \
    --extern "sha2=$(ls "$d"/libsha2-*.rlib)" \
    --extern "uor_r4_tokenizer=$(ls "$d"/libuor_r4_tokenizer-*.rlib)" \
    "$stage/codex-4376/data/materialize.rs" -o "$bin"
"$bin" "$p/train_v0.2.json" \
    "$runs/20261128-codex-grounded-reset/inputs/tokenizer.json" \
    "$runs/20261128-codex-v3-source-train.8ZFNo31n/acceptance.jsonl" \
    "$p/gate/graph-first/reserved/train-pairs.jsonl" \
    "$c/train.jsonl" "$c/provisional-reserved.jsonl" "$review" "$out"
(
    cd "$out/cases"
    find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --status -c members.sha256
)
cp -- "$review" "$out/review-exclusions.json"
(
    cd "$out"
    sha256sum gate.json inspection.jsonl review-exclusions.json cases/members.sha256 > members.sha256
    sha256sum --strict --status -c members.sha256
)
