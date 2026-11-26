#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
base=/mnt/plexpool/uor-r4-corpus/runs
r="$base/20261125-codex-governing-source-pairs"
q="$base/20261125-codex-within-prompt-scope-margin"
b="$base/20261125-codex-bound-instruction-state"
prev="$q/repo-methods-v1/docs/loop/tasks/m2-train-grounded-replies/codex-4281"
lock="$q/device-build-v1/source/codex-4281/fit/device-wick.sh"
held="$r/held/primary"
panel="$held/panel-v1"
ref="$panel/fresh/reference.json"
mode=${1:?export, rank, link, compare or writer}
arm=${2:-}
sha() { sha256sum "$1" | cut -d' ' -f1; }
case "$arm" in
baseline) models="$b/fit-physical-v1/models"; banks="$r/train-v1/baseline.words" ;;
candidate) models="$r/models"; banks="$r/fit-v1/primary.words" ;;
controls|"") models=; banks= ;;
*) exit 64 ;;
esac
exported="$r/export-$arm-v1"
physical="$r/rank-$arm-v1"
cap="$held/capture-$arm-v1"
case "$mode" in
export)
    test -n "$models"
    # The external registration pins the executable and the held design independently.
    config="$r/config-v1.sha256"
    test "$(sha "$config")" = "${3:?frozen config hash}"
    sha256sum --quiet --strict -c "$config"
    tool=$(awk '$2 ~ "/governing-scope-artifact$" {print $2}' "$config")
    (cd "$panel" && sha256sum --quiet --strict -c SHA256SUMS)
    mkdir "$exported"
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$exported/resources.txt" \
        "$tool" replay "$b/fit-physical-v1/models" "$b/custody-v1/signed/tokenizer.json" "$models" \
        "$(sha "$models/manifest.jsonl")" "$ref" "$(sha "$ref")" "$exported/export" > "$exported/stdout.log" 2> "$exported/stderr.log"
    jq -e --arg h "$(sha "$ref")" --arg m "$(sha "$models/manifest.jsonl")" \
        '.reference_sha256==$h and .models_manifest_sha256==$m' "$exported/export/rust.json" >/dev/null
    sha256sum "$tool" "$config" "$models/manifest.jsonl" "$panel/SHA256SUMS" "$ref" > "$exported/inputs.sha256"
    (cd "$exported" && sha256sum inputs.sha256 resources.txt *.log export/* > SHA256SUMS)
    ;;
rank)
    test -n "$models"
    bash "$lock" "$r/lease-rank-$arm-v1" bash "$prev/qualify-wick.sh" rank "$banks" "$exported" "$ref" "$physical"
    ;;
link)
    test -n "$models"
    bash "$prev/qualify-wick.sh" link "$cap" fresh "$panel" "$models" "$exported/export" \
        "$physical" "$r/link-$arm-v1" "$arm"
    ;;
compare)
    out="$r/rank-comparison-v1"
    mkdir "$out"
    bash "$prev/qualify-wick.sh" same-query "$r/export-baseline-v1" "$r/export-candidate-v1" > "$out/input-parity.json"
    jq -ne --slurpfile before "$r/export-baseline-v1/export/source-inventory.jsonl" \
      --slurpfile after "$r/export-candidate-v1/export/source-inventory.jsonl" --slurpfile reference "$ref" \
      -f "$prev/rank-readout.jq" > "$out/ranks.json"
    sha256sum "$r/"link-{baseline,candidate}-v1/SHA256SUMS "$ref" "$prev/rank-readout.jq" > "$out/inputs.sha256"
    (cd "$out" && sha256sum *.json inputs.sha256 > SHA256SUMS)
    ;;
writer)
    test -n "$arm"
    bash "$lock" "$r/lease-writer-$arm-v1" bash "$prev/qualify-wick.sh" writer "$cap" "$r/writer-$arm-v1"
    ;;
*) exit 64 ;;
esac
