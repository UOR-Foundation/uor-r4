#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed #4163 run root}")
calibration="$writer/calibration"
lab="$writer/source/docs/labs/question-causal-state/job-copy"
new="$writer/target/release/job-copy-writer"
old="$prior/writer/target/release/job-advance-writer"
input="$prior/capture/home-writer-input.json"
gold="$prior/capture/gold-base.json"
d11=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
mkdir "$calibration"
cd "$calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256) > prior-inputs.check
sha256sum "$new" "$old" "$d11" "$input" "$gold" > inputs.sha256
jq 'map({key:.id,value:(.pair|split("-")|last)}) | from_entries' "$gold" > ending-after-capture.json
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]' \
  "$input" > off-boundary-input.json
for state in nothing home; do
  for arm in advance persistent; do
    "$new" "$d11" "$state" "$arm" "$input" > "$arm-$state.json" 2> "$arm-$state.stderr"
    "$new" "$d11" "$state" "$arm" off-boundary-input.json > "off-$arm-$state.json" 2> "off-$arm-$state.stderr"
    jq -e 'length == 1 and (.[0].baseline.passes as $p |
      ($p|length)>0 and all($p[]; (.steps|length)>0 and .job_copy == null and .job_advance.event == null))' \
      "off-$arm-$state.json" > "off-$arm-$state.check"
  done
  cmp "off-advance-$state.json" "off-persistent-$state.json"
  "$old" "$d11" "$state" advance off-boundary-input.json > "off-predecessor-$state.json"
  jq 'map(del(.baseline.passes[].job_copy))' "off-advance-$state.json" | cmp - "off-predecessor-$state.json"
  jq 'map(del(.baseline.passes[].job_copy))' "advance-$state.json" | cmp - "$prior/results/advance-$state.json"
  jq -en --slurpfile advance "advance-$state.json" --slurpfile persistent "persistent-$state.json" \
     --slurpfile ending ending-after-capture.json --slurpfile packet "$input" \
     -f "$lab/verify-calibration.jq" > "$state-summary.json"
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
