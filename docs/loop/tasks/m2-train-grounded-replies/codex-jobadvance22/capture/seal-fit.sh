#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick job-advance run root}")
prior=$(realpath "${2:?sealed job-value run root}")
capture="$run/capture"
calibration="$run/writer/calibration"
audit="$run/audit"
packet="$capture/home-writer-input.json"
artifact=$(awk 'NR == 2 {print $2}' "$capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR == 3 {print $2}' "$capture/frozen-inputs.sha256")
candidate="$run/writer/target/release/job-advance-writer"
predecessor="$prior/writer/target/release/job-value-writer"
cd "$audit"
test -s FIT.md
test ! -e FIT.sha256
(
  cd "$capture"
  sha256sum -c frozen-inputs.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION-TOOL.sha256 QUESTION.sha256 git-novelty.sha256 immediate-predecessor.sha256
  test ! -s origin-main-novelty-hits.txt
  jq -e '.rows==384 and .prior_rows==6560 and .shared_ids==[] and .shared_values==[] and .shared_turns==[]' prior-overlap.json
  jq -e '.matched_groups==64 and .attempted==384' matched-check.json
  jq -e 'keys==["home_form","job_form","rows"] and (.rows|length==384 and all(.[]; keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]))' "$packet"
  jq -e 'length==384 and (group_by(.pair_id)|length==192)' manifest.json
  jq -e 'length==384 and all(.[]; .gold[-1]==1 and (.gold|length)<=48)' reference-final.json
  jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' train-overlap.json train-value-overlap.json
  jq -e '.==true' writer-schema.check role-swap.check intent-diff.check planned-vs-captured-home.check
  jq -es --slurpfile packet "$packet" --slurpfile vocab "$tokenizer" --slurpfile source source-spans.json \
    --slurpfile span terminal-role-spans.json --slurpfile reference reference-final.json \
    -f "$audit/review-physical-spans.jq" records.jsonl > "$audit/physical-spans.json"
  jq 'del(.records)' "$audit/physical-spans.json" > "$audit/physical-spans-summary.json"
) > capture-independent.check
(cd "$prior/results" && sha256sum -c raw.sha256 inputs.sha256) > prior-independent.check
comm -3 <(sort "$prior/writer/source-tree.sha256") <(sort "$run/writer/source-tree.sha256") |
  cut -d" " -f3- | sort -u > changed-source-paths.txt
if grep -Ev "^source/(crates/uor-r4-discrete/src/(job_advance|form_order|job_value|conjunction|persistent_cursor_diagnostic)\.rs|docs/labs/question-causal-state/job-advance/[^/]+)$" changed-source-paths.txt; then
  exit 1
fi
grep -F "test result: ok. 76 passed; 0 failed" "$run/writer/runtime-tests.log" > finite-tests.check
(
  cd "$run/writer"
  sha256sum -c source-and-binary.sha256 source-tree.sha256
  cd "$calibration"
  sha256sum -c calibration.sha256 inputs.sha256
) > writer-independent.check
for state in nothing home; do
  jq -e --slurpfile native "$calibration/native-$state.json" \
    --slurpfile advance "$calibration/advance-$state.json" \
    --slurpfile manifest "$prior/capture/manifest.json" \
    --slurpfile spans "$prior/capture/source-spans.json" \
    -f review-calibration.jq "$prior/results/user-$state.json" > "historical-$state.json"
  jq -e -s 'length==2 and all(.[]; length==1 and all(.[0].baseline.passes[]; .job_advance.event==null and (.steps|length)>0)) and
    (map(map(del(.baseline.passes[].job_advance))) | .[0]==.[1])' \
    "$calibration/off-native-$state.json" "$calibration/off-advance-$state.json" > "off-boundary-$state.check"
done
sha256sum "$predecessor" "$candidate" "$artifact" "$packet" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc seal-fit.sh review-calibration.jq review-physical-spans.jq dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check physical-spans.json physical-spans-summary.json prior-independent.check writer-independent.check changed-source-paths.txt finite-tests.check \
  historical-{nothing,home}.json off-boundary-{nothing,home}.check \
  ../capture/{frozen-inputs,PRESEAL,CAPTURE,QUESTION-TOOL,QUESTION,git-novelty}.sha256 \
  ../writer/{source-and-binary,source-tree}.sha256 ../writer/calibration/calibration.sha256 > FIT.sha256
sha256sum -c FIT.sha256 > FIT.check
