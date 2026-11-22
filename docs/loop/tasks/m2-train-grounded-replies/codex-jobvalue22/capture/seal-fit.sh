#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick job-value run root}")
prior=$(realpath "${2:?Wick job-is run root}")
cd "$run/audit"
test -s FIT.md
test ! -e FIT.sha256
packet="$run/capture/home-writer-input.json"
artifact=$(awk 'NR==2 {print $2}' "$run/capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3 {print $2}' "$run/capture/frozen-inputs.sha256")
(
  cd "$run/capture"
  sha256sum -c PRESEAL.sha256 CAPTURE.sha256 QUESTION-TOOL.sha256 QUESTION.sha256 git-novelty.sha256
  test -s git-novelty-check.txt
  test ! -s origin-main-novelty-hits.txt
  jq -e '.rows==384 and .prior_rows==6176 and .shared_ids==[] and .shared_values==[] and .shared_turns==[]' prior-overlap.json
  jq -e '.attempted==384 and .matched_groups==64' matched-check.json
  jq -e '.rows | length==384' "$packet"
  jq -e 'length==384 and all(.[]; .gold[-1]==1 and (.gold|length)<=48)' reference-final.json
  jq -e '. == true' writer-schema.check role-swap.check intent-diff.check planned-vs-captured-home.check
  jq -es --slurpfile packet "$packet" --slurpfile vocab "$tokenizer" --slurpfile source source-spans.json \
    --slurpfile span terminal-role-spans.json --slurpfile reference reference-final.json \
    -f "$run/audit/review-physical-spans.jq" records.jsonl > "$run/audit/physical-spans.json"
) > capture-independent.check
(
  cd "$run/writer"
  sha256sum -c source-and-binary.sha256 source-tree.sha256
  cd calibration
  sha256sum -c calibration.sha256 inputs.sha256
) > writer-independent.check
(cd "$prior/results" && sha256sum -c raw.sha256) > prior-independent.check
for state in nothing home; do
  (
    cd "$run/writer/calibration"
    for arm in assistant user; do
      jq -e --arg arm "$arm" --slurpfile native "native-$state.json" --slurpfile changed "$arm-$state.json" \
        --slurpfile packet "$prior/capture/home-writer-input.json" -f "$run/audit/review-calibration.jq" \
        "$prior/results/successor-$state.json" > "$run/audit/independent-calibration-$arm-$state.json"
      jq -e '.passes==768 and .armed==640 and .supplied==640' "$run/audit/independent-calibration-$arm-$state.json" > /dev/null
    done
    jq -e -s '
      map(map(.baseline.passes |= map(
        if .job_value.event == null and (.steps|length)>0 then del(.job_value)
        else error("off-boundary trace targeted or empty") end)))
      | length==3 and .[0]==.[1] and .[0]==.[2]
    ' "off-native-$state.json" "off-assistant-$state.json" "off-user-$state.json" > "$run/audit/off-boundary-$state.check"
  )
done
sha256sum "$prior/writer/target/release/job-is-writer" "$run/writer/target/release/job-value-writer" "$artifact" "$packet" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc seal-fit.sh dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check writer-independent.check prior-independent.check review-physical-spans.jq physical-spans.json review-calibration.jq \
  independent-calibration-{assistant,user}-{nothing,home}.json off-boundary-{nothing,home}.check \
  ../capture/{PRESEAL,CAPTURE,QUESTION-TOOL,QUESTION,git-novelty}.sha256 ../capture/git-novelty-check.txt \
  ../writer/source-and-binary.sha256 ../writer/source-tree.sha256 ../writer/calibration/calibration.sha256 > FIT.sha256
sha256sum -c FIT.sha256 > FIT.check
