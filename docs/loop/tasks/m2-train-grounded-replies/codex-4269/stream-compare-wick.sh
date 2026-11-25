#!/usr/bin/env bash
set -euo pipefail
test "$#" -eq 2
ordinary=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
for arm in stock previous native-all native-left native-right ordered-all ordered-left ordered-right permuted-all; do
  for cohort in held regress stops; do
    raw="$ordinary/$arm/raw/$cohort"
    (cd "$raw" && sha256sum --strict --quiet -c raw.sha256)
    # Include both turns. Only the independent reader decision labels and outer
    # artifact identities differ mechanically when two selectors take the same path.
    jq -cS '{id,exit,turns:[.record.turns[]|{user,prompt_ids,reply_ids,reply_text,stop}]}' "$raw/rows.jsonl" |
      sha256sum | cut -d' ' -f1 > "$out/$arm-$cohort-visible.sha256"
    jq -cS '{id,exit,turns:[.record.turns[]|del(.role_action_trace.routing)]}' "$raw/rows.jsonl" |
      sha256sum | cut -d' ' -f1 > "$out/$arm-$cohort-writer.sha256"
  done
done
for cohort in held regress stops; do
  for lane in visible writer; do
    for arm in native-all native-left native-right; do
      cmp "$out/previous-$cohort-$lane.sha256" "$out/$arm-$cohort-$lane.sha256"
    done
    for arm in ordered-left ordered-right; do
      cmp "$out/ordered-all-$cohort-$lane.sha256" "$out/$arm-$cohort-$lane.sha256"
    done
  done
done
(cd "$out" && sha256sum ./*.sha256 > SHA256SUMS)
