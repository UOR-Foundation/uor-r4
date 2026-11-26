#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-governing-source-pairs
h="$r/held/primary"
out=$(realpath -m "${1:?fresh compact evidence directory}")
mkdir "$out"
for arm in baseline candidate; do
    grade="$h/grade-$arm-v1"
    (cd "$grade" && sha256sum --strict --quiet -c SHA256SUMS)
    jq -e -f "$here/paired.jq" "$grade/$arm/fresh.json" > "$out/$arm.json"
    jq -e '[.[]|select(.retained)]|length' "$grade/$arm/regress.json" > "$out/retention-$arm.json"
    jq -e '{enrolled:length,retries:map(select(.retry))|length,first_steps:map(.second_turn.first_steps)|add,
      retry_steps:map(.second_turn.retry_steps)|add,returned_steps:map(.second_turn.returned_steps)|add,
      stock_caps:map(select(.expected_scope=="defer" and .stock_expected_stop=="max_tokens"))|length}' \
      "$grade/$arm/fresh.json" > "$out/steps-$arm.json"
    cp "$r/rank-$arm-v1/receipt.json" "$out/rank-parity-$arm.json"
    cp "$r/link-$arm-v1/receipt.json" "$out/ordinary-rank-$arm.json"
done
for arm in baseline candidate controls; do
    cp "$r/writer-$arm-v1/summary.json" "$out/writer-$arm.json"
done
for when in before after; do
    cp "$r/$when-v1/summary.json" "$out/train-$when.json"
    jq -s '{at_or_above_positive_64:map(select(.gap>=64))|length,at_or_below_negative_64:map(select(.gap<=-64))|length,
      between_boundaries:map(select(.gap > -64 and .gap < 64))|length}' "$r/$when-v1/rows.jsonl" > "$out/clip-$when.json"
done
cp "$r/pooled-rescore.json" "$out/"
cp "$r/fit-v1/primary.jsonl" "$out/fit.jsonl"
cp "$r/fit-v1/GPU-FIT.sha256" "$out/"
cp "$r/config-v1.sha256" "$out/"
cp "$r/models/manifest.jsonl" "$out/models.jsonl"
cp "$r/rank-comparison-v1/"{ranks.json,input-parity.json} "$out/"
cp "$h/control-audit-v1/summary.json" "$out/controls.json"
jq '{first:.overall.attempted.position_movement,returned:.overall.returned.position_movement,
     by_direction:[.by_scope[]|{scope,first:.metrics.attempted.position_movement,returned:.metrics.returned.position_movement}]}' \
     "$h/comparison-v1/fresh.json" > "$out/movement.json"
jq -ne --slurpfile before "$h/grade-baseline-v1/baseline/fresh.json" --slurpfile after "$h/grade-candidate-v1/candidate/fresh.json" \
    --slurpfile reference "$h/panel-v1/fresh/reference.json" --slurpfile raw_gold "$h/capture-controls-v1/correct/fresh/rows.jsonl" \
    --slurpfile learn_b "$r/export-baseline-v1/export/rust.jsonl" --slurpfile learn_c "$r/export-candidate-v1/export/rust.jsonl" \
    -f "$here/examples.jq" > "$out/examples.json"
sha256sum "$h"/grade-{baseline,candidate,controls}-v1/SHA256SUMS "$h/comparison-v1/SHA256SUMS" "$r/config-v1.sha256" \
    "$r/before-v1/SHA256SUMS" "$r/after-v1/SHA256SUMS" "$r/fit-v1/GPU-FIT.sha256" "$r/models/PACK.sha256" \
    "$r"/writer-{baseline,candidate,controls}-v1/SHA256SUMS "$r"/link-{baseline,candidate}-v1/SHA256SUMS \
    "$r/rank-comparison-v1/SHA256SUMS" "$here/"{paired.jq,examples.jq,collect-wick.sh} > "$out/inputs.sha256"
(cd "$out" && sha256sum * > SHA256SUMS)
