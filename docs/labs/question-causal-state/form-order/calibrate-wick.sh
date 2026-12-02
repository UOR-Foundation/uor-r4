#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed home-handoff run root}")
out="$writer/calibration"
package="$writer/source/docs/labs/question-causal-state/form-order"
d11=$(awk 'NR == 2 {print $2}' "$prior/capture/frozen-inputs.sha256")
new="$writer/target/release/form-order"
old="$prior/writer/target/release/home-handoff"
input="$prior/capture/home-writer-input.json"
mkdir "$out"
cd "$out"
(cd "$prior/writer" && sha256sum -c source-and-binary.sha256) > prior-writer.check
(cd "$prior/results" && sha256sum -c raw.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256 && sha256sum -c GRADING-INPUTS.sha256) > prior-inputs.check
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
date -u +%FT%T.%NZ > start.utc

for state in nothing home; do
  "$old" "$d11" "$state" handoff "$input" > "$state-prior.json" 2> "$state-prior.stderr"
  cmp "$state-prior.json" "$prior/results/handoff-$state.json"
  for arm in native reversed; do
    "$new" "$d11" "$state" "$arm" "$input" > "$state-$arm.json" 2> "$state-$arm.stderr"
  done
  jq 'map(.baseline.passes[] |= del(.form_order))' "$state-native.json" > "$state-native-clean.json"
  cmp "$state-native-clean.json" "$state-prior.json"
  jq -en --slurpfile native "$state-native.json" --slurpfile reversed "$state-reversed.json" \
    -f "$package/verify-calibration.jq" > "$state-summary.json"
done

date -u +%FT%T.%NZ > end.utc
sha256sum inputs.sha256 ./*.check ./*.utc ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
