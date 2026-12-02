#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed #4164 run root}")
lab="$writer/source/docs/labs/question-causal-state/is-witness"
new="$writer/target/release/is-witness-writer"
old="$prior/writer/target/release/job-copy-writer"
input="$prior/capture/home-writer-input.json"
d11=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"
(cd "$prior/results" && sha256sum -c raw.sha256 && sha256sum -c inputs.sha256) > prior-results.check
sha256sum "$new" "$old" "$d11" "$input" > inputs.sha256
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]'   "$input" > off-role.json
for state in nothing home; do
  for arm in baseline authenticated wrong; do
    "$new" "$d11" "$state" "$arm" "$input" > "$arm-$state.json" 2> "$arm-$state.stderr"
    "$new" "$d11" "$state" "$arm" off-role.json > "off-$arm-$state.json" 2> "off-$arm-$state.stderr"
    jq -e 'length == 1 and all(.[0].baseline.passes[];
      .is_witness.outcome == "out_of_scope" and .is_witness.candidate_event == null)'       "off-$arm-$state.json" > "off-$arm-$state.check"
  done
  jq 'map(del(.baseline.passes[].is_witness))' "baseline-$state.json"     | cmp - "$prior/results/persistent-$state.json"
  "$old" "$d11" "$state" persistent off-role.json > "off-predecessor-$state.json"
  for arm in baseline authenticated wrong; do
    jq 'map(del(.baseline.passes[].is_witness))' "off-$arm-$state.json"       | cmp - "off-predecessor-$state.json"
  done
  jq -en --slurpfile baseline "baseline-$state.json"     --slurpfile authenticated "authenticated-$state.json"     --slurpfile wrong "wrong-$state.json" --slurpfile packet "$input"     -f "$lab/verify-calibration.jq" > "$state-summary.json"
done
sha256sum inputs.sha256 ./*.check ./*.json ./*.stderr > calibration.sha256
sha256sum -c calibration.sha256
