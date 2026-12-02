#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?candidate writer root}")
prior=$(realpath "${2:?sealed #4165 run root}")
lab="$writer/source/docs/labs/question-causal-state/copy-evidence"
new="$writer/target/release/copy-evidence-writer"
input="$prior/capture/home-writer-input.json"
artifact=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
(cd "$prior/writer/calibration" && sha256sum -c calibration.sha256) > prior-calibration.check
sha256sum "$new" "$artifact" "$input" "$prior/writer/calibration/off-role.json" > inputs.sha256

for state in nothing home; do
  for arm in baseline entry advance both wrong stale; do
    "$new" "$artifact" "$state" "$arm" "$input" > "$arm-$state.json" 2> "$arm-$state.stderr"
    "$new" "$artifact" "$state" "$arm" "$prior/writer/calibration/off-role.json"       > "off-$arm-$state.json" 2> "off-$arm-$state.stderr"
    jq -e 'length == 1 and all(.[0].baseline.passes[];
      .copy_evidence.entry == null and .copy_evidence.advance == [] and
      .copy_evidence.period_source == null)' "off-$arm-$state.json" > "off-$arm-$state.check"
    jq 'map(del(.baseline.passes[].copy_evidence))' "off-$arm-$state.json"       | cmp - "$prior/writer/calibration/off-authenticated-$state.json"
  done
  jq 'map(del(.baseline.passes[].copy_evidence))' "baseline-$state.json"     | cmp - "$prior/results/authenticated-$state.json"
  for arm in baseline entry advance both wrong stale; do
    jq -en --arg arm "$arm" --slurpfile reference "baseline-$state.json"       --slurpfile candidate "$arm-$state.json" --slurpfile input "$input"       -f "$lab/verify-calibration.jq" > "$arm-$state-summary.json"
  done
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
