#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?provide the Wick run}")
repo=$(realpath "${2:?provide the audited source tree}")
prior=${3:?provide the pinned prior third-period run}
audit="$run/audit"
capture="$run/capture"
checks="$repo/docs/labs/question-causal-state"
reference="$checks/third-period-audit"
mkdir -p "$audit"
cd "$capture"
sha256sum -c PRESEAL.sha256 > "$audit/preseal-check.txt"
sha256sum -c frozen-inputs.sha256 > "$audit/frozen-inputs-check.txt"
tokenizer=$(awk 'NR==3{print $2}' frozen-inputs.sha256)
train=$(awk 'NR==4{print $2}' frozen-inputs.sha256)
overlap=$(awk 'NR==5{print $2}' frozen-inputs.sha256)
cd "$audit"
CARGO_TARGET_DIR="$audit/reference-target" cargo build --release --locked --offline \
  --manifest-path "$reference/Cargo.toml" > reference-build.log 2>&1
reference-target/release/third-period-reference "$tokenizer" "$capture/manifest.json" > gold.json
"$overlap" "$tokenizer" "$train" "$capture/manifest.json" > train-turns.json
"$overlap" "$tokenizer" "$train" "$capture/train-value-input.json" > train-values.json
jq -e --slurpfile archived "$prior/capture/past-capture-index.json" \
  --slurpfile third "$prior/capture/manifest.json" '  ([ $archived[0][], $third[0][] ] |map({id,job_value,home_value,turns})|sort_by(.id)) ==
  (map({id,job_value,home_value,turns})|sort_by(.id))' \
  "$capture/past-capture-index.json" > prior-index-check.txt
