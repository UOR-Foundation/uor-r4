#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?job-is run root}")
predecessor=$(realpath "${2:?pointer-role run root}")
cd "$run/audit"
candidate="$run/writer/target/release/job-is-writer"
prior="$predecessor/writer/target/release/role-writer"
artifact=$(awk 'NR==2 {print $2}' "$run/capture/frozen-inputs.sha256")
packet="$run/capture/home-writer-input.json"
test -s FIT.md
test ! -e FIT.sha256

(
  cd "$run/capture"
  sha256sum -c PRESEAL.sha256 CAPTURE.sha256 QUESTION-TOOL.sha256 QUESTION.sha256
  jq -e '.rows==384 and .prior_rows==5792 and .shared_ids==[] and .shared_values==[] and .shared_turns==[]' prior-overlap.json
  jq -e '.attempted==384 and .matched_groups==64' matched-check.json
  jq -e '.rows | length==384' "$packet"
  jq -e 'length==384 and all(.[]; .gold[-1]==1 and (.gold|length)<=48)' reference-final.json
  jq -e '. == true' writer-schema.check role-swap.check intent-diff.check planned-vs-captured-home.check
  jq -es 'length==384 and all(.[]; (.transcript|fromjson|.turns) as $turns |
    ($turns|length)==2 and all($turns[]; .stop=="eos" and .reply_ids[-1]==1) and
    (($turns[0].prompt_ids+$turns[0].reply_ids) as $prefix |
    $turns[1].prompt_ids[:($prefix|length)]==$prefix))' records.jsonl
) > capture-independent.check
(
  cd "$run/writer"
  sha256sum -c source-and-binary.sha256
  sha256sum -c source-tree.sha256
  cd calibration
  sha256sum -c calibration.sha256
  sha256sum -c inputs.sha256
) > writer-independent.check
for state in nothing home; do
  (
    cd "$run/writer/calibration"
    jq -e --slurpfile native "native-$state.json" --slurpfile successor "successor-$state.json"       --slurpfile literal "literal-$state.json" -f "$run/audit/review-calibration.jq"       "prior-$state.json" > "$run/audit/independent-calibration-$state.json"
    jq -e -s '
      map(map(.baseline.passes |= map(
        if .job_is.event == null and (.steps|length)>0 then del(.job_is)
        else error("off-boundary trace unexpectedly targeted or empty") end)))
      | length==3 and .[0]==.[1] and .[0]==.[2]
    ' "off-native-$state.json" "off-successor-$state.json" "off-literal-$state.json"       > "$run/audit/off-boundary-$state.check"
  )
  jq -e 'length==2 and all(.[]; .passes==640 and .armed==640 and .supplied==640 and
    .same_token_as_native==384 and .native_sourced_same_token==128)' "independent-calibration-$state.json" > /dev/null
done

sha256sum "$prior" "$candidate" "$artifact" "$packet" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc seal-fit.sh dispatch-inputs.sha256 dispatch-inputs.check   capture-independent.check writer-independent.check review-calibration.jq   independent-calibration-{nothing,home}.json off-boundary-{nothing,home}.check   ../capture/{PRESEAL,CAPTURE,QUESTION-TOOL,QUESTION}.sha256   ../writer/source-and-binary.sha256 ../writer/source-tree.sha256   ../writer/calibration/calibration.sha256 > FIT.sha256
sha256sum -c FIT.sha256 > FIT.check
