#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed job-value run root}")
calibration="$writer/calibration"
lab="$writer/source/docs/labs/question-causal-state/job-advance"
new="$writer/target/release/job-advance-writer"
input="$prior/capture/home-writer-input.json"
gold="$prior/capture/gold-base.json"
d11=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
mkdir "$calibration"
cd "$calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256) > prior-inputs.check
sha256sum "$new" "$d11" "$input" "$gold" > inputs.sha256
jq 'map({key:.id,value:(.pair|split("-")|last)}) | from_entries' "$gold" > ending-after-capture.json
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]' \
  "$input" > off-boundary-input.json

for state in nothing home; do
  for arm in native advance; do
    "$new" "$d11" "$state" "$arm" "$input" > "$arm-$state.json" 2> "$arm-$state.stderr"
    "$new" "$d11" "$state" "$arm" off-boundary-input.json > "off-$arm-$state.json" 2> "off-$arm-$state.stderr"
    jq -e 'length == 1 and (.[0].baseline.passes as $p |
      ($p|length)>0 and all($p[]; (.steps|length)>0 and .job_advance.event == null))' \
      "off-$arm-$state.json" > "off-$arm-$state.check"
    jq 'map(del(.baseline.passes[].job_advance))' "off-$arm-$state.json" > "off-$arm-$state-clean.json"
  done
  cmp "off-native-$state-clean.json" "off-advance-$state-clean.json"
  jq 'map(del(.baseline.passes[].job_advance))' "native-$state.json" > "native-$state-clean.json"
  cmp "native-$state-clean.json" "$prior/results/user-$state.json"
  jq -en --slurpfile native "native-$state.json" --slurpfile advance "advance-$state.json" \
    --slurpfile ending ending-after-capture.json -f "$lab/verify-calibration.jq" > "$state-summary.json"
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
