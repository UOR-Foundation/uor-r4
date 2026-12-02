#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick job-copy run root}")
prior=$(realpath "${2:?sealed job-advance run root}")
capture="$run/capture"
calibration="$run/writer/calibration"
audit="$run/audit"
packet="$capture/home-writer-input.json"
artifact=$(awk 'NR == 2 {print $2}' "$capture/frozen-inputs.sha256")
candidate="$run/writer/target/release/job-copy-writer"
predecessor="$prior/writer/target/release/job-advance-writer"
cd "$audit"
test -s FIT.md
test ! -e FIT.sha256
"$capture/verify-capture.sh" "$capture" "$audit" > capture-independent.check
(cd "$prior/results" && sha256sum -c raw.sha256 inputs.sha256) > prior-independent.check
comm -3 <(sort "$prior/writer/source-tree.sha256") <(sort "$run/writer/source-tree.sha256") |
  cut -d" " -f3- | sort -u > changed-source-paths.txt
if grep -Ev "^source/(crates/uor-r4-discrete/src/(job_copy|job_advance|form_order|job_value|conjunction|persistent_cursor_diagnostic)\.rs|docs/labs/question-causal-state/job-copy/[^/]+)$" changed-source-paths.txt; then
  exit 1
fi
(
  cd "$run/writer"
  sha256sum -c source-and-binary.sha256 source-tree.sha256
  cd "$calibration"
  sha256sum -c calibration.sha256 inputs.sha256
) > writer-independent.check
for state in nothing home; do
  jq -e --slurpfile advance "$calibration/advance-$state.json" \
    --slurpfile persistent "$calibration/persistent-$state.json" \
    --slurpfile manifest "$prior/capture/manifest.json" \
    --slurpfile spans "$prior/capture/source-spans.json" \
    -f review-calibration.jq "$prior/results/advance-$state.json" > "historical-$state.json"
  jq -e 'map(select(.ending=="job" and .pass==0 and .kind=="released" and .rows==128))|length==1' "historical-$state.json" > "historical-$state.check"
  jq -e -s 'length==3 and all(.[]; length==1 and all(.[0].baseline.passes[];
    .job_copy==null and .job_advance.event==null and (.steps|length)>0)) and
    (map(map(del(.baseline.passes[].job_copy))) as $arms | all($arms[]; .==$arms[0]))' \
    "$calibration/off-predecessor-$state.json" "$calibration/off-advance-$state.json" \
    "$calibration/off-persistent-$state.json" > "off-boundary-$state.check"
done
grep -E 'test result: ok\. [0-9]+ passed; 0 failed' "$run/writer/runtime-tests.log" > finite-tests.check
sha256sum "$predecessor" "$candidate" "$artifact" "$packet" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc seal-fit.sh review-calibration.jq dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check physical-spans.json physical-spans-summary.json gold-cap-summary.json \
  prior-independent.check writer-independent.check changed-source-paths.txt finite-tests.check \
  historical-{nothing,home}.{json,check} off-boundary-{nothing,home}.check \
  ../capture/{verify-capture.sh,review-physical-spans.jq} \
  ../capture/{frozen-inputs,PRESEAL,CAPTURE,QUESTION-TOOL,QUESTION,git-novelty}.sha256 \
  ../writer/{source-and-binary,source-tree}.sha256 ../writer/calibration/{calibration,inputs}.sha256 > FIT.sha256
sha256sum -c FIT.sha256 > FIT.check
