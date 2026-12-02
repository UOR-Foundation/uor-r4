#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick is-witness run}")
prior=$(realpath "${2:?sealed #4164 run}")
candidate=$(realpath "${3:?candidate binary}")
capture="$run/capture"
audit="$run/audit"
old="$prior/writer/target/release/job-copy-writer"
d11=$(awk 'NR==3 {print $2}' "$prior/results/inputs.sha256")
packet="$prior/capture/home-writer-input.json"
cd "$audit"
(cd "$prior/results" && sha256sum -c raw.sha256 inputs.sha256) > prior-results.check
(cd "$prior/capture" && sha256sum -c CAPTURE.sha256 QUESTION.sha256) > prior-capture.check
sha256sum "$old" "$candidate" "$d11" "$packet" > calibration-inputs.sha256
jq '.rows = [.rows[0] | .role = "home" | .job_entry_start = null | .home_entry_start = null]' \
  "$packet" > no-op.json
for state in nothing home; do
  for arm in baseline authenticated wrong; do
    "$candidate" "$d11" "$state" "$arm" "$packet" > "historical-$arm-$state.json" 2> "historical-$arm-$state.stderr"
    "$candidate" "$d11" "$state" "$arm" no-op.json > "no-op-$arm-$state.json" 2> "no-op-$arm-$state.stderr"
  done
  "$old" "$d11" "$state" persistent no-op.json > "no-op-prior-$state.json" 2> "no-op-prior-$state.stderr"
  jq -es '
    .[0] as $prior |
    (length==4) and
    (all(.[1:][]; length==1 and all(.[0].baseline.passes[];
      (.steps|length)>0 and .is_witness.candidate_event==null and
      .is_witness.expected_source==null and .is_witness.presented_source==null) and
      map(del(.baseline.passes[].is_witness))==$prior))
  ' "no-op-prior-$state.json" "no-op-baseline-$state.json" "no-op-authenticated-$state.json" "no-op-wrong-$state.json" > "no-op-$state.check"
  jq -e --slurpfile baseline "historical-baseline-$state.json" --slurpfile auth "historical-authenticated-$state.json" \
    --slurpfile wrong "historical-wrong-$state.json" --slurpfile input "$packet" \
    -f "$capture/review-is-witness.jq" "$prior/results/persistent-$state.json" > "historical-$state.json"
  jq 'del(.records)' "historical-$state.json" > "historical-$state-summary.json"
done
sha256sum calibration-inputs.sha256 prior-{results,capture}.check no-op*.{json,stderr,check} historical*.json historical-*.stderr \
  "$capture/independent-calibration.sh" "$capture/review-is-witness.jq" > calibration.sha256
sha256sum -c calibration.sha256 > calibration.check
