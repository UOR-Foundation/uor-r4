#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed pointer-role run root}")
calibration="$writer/calibration"
new="$writer/target/release/job-is-writer"
old="$prior/writer/target/release/role-writer"
input="$prior/capture/home-writer-input.json"
d11=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
checks="$writer/source/docs/labs/question-causal-state/job-is/verify-calibration.jq"
mkdir "$calibration"
cd "$calibration"
(cd "$prior/results" && sha256sum -c raw.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256) > prior-inputs.check
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]' \
  "$input" > off-boundary-input.json

for state in nothing home; do
  "$old" "$d11" "$state" assistant "$input" > "prior-$state.json" 2> "prior-$state.stderr"
  cmp "prior-$state.json" "$prior/results/assistant-$state.json"
  for arm in native successor literal; do
    "$new" "$d11" "$state" "$arm" "$input" > "$arm-$state.json" 2> "$arm-$state.stderr"
    "$new" "$d11" "$state" "$arm" off-boundary-input.json > "off-$arm-$state.json" 2> "off-$arm-$state.stderr"
    jq -e 'length == 1 and (.[0].baseline.passes as $p |
      ($p|length)>0 and all($p[]; (.steps|length)>0 and .job_is.event == null))' \
      "off-$arm-$state.json" > "off-$arm-$state.check"
    jq -S 'map(.baseline.passes[] |= del(.job_is))' "off-$arm-$state.json" > "off-$arm-$state-clean.json"
  done
  cmp "off-native-$state-clean.json" "off-successor-$state-clean.json"
  cmp "off-native-$state-clean.json" "off-literal-$state-clean.json"
  jq -S 'map(.baseline.passes[] |= del(.job_is))' "native-$state.json" > "native-$state-clean.json"
  jq -S . "prior-$state.json" > "prior-$state-sorted.json"
  cmp "native-$state-clean.json" "prior-$state-sorted.json"
  jq -en --slurpfile native "native-$state.json" --slurpfile successor "successor-$state.json" \
    --slurpfile literal "literal-$state.json" -f "$checks" > "$state-summary.json"
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
