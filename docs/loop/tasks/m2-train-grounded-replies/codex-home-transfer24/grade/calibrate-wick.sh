#!/usr/bin/env bash
set -euo pipefail
grade=$(cd "$(dirname "$0")" && pwd -P)
archive="$(dirname "$(dirname "$grade")")/20261124-codex-thirdjobaction/capture/primary"
out=$(realpath -m "${1:?new calibration directory}")
tokenizer=/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json
(cd "$archive" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256)
mkdir "$out"
jq -e -f "$grade/cases.jq" "$archive/reference.json" > "$out/cases.json"
jq -e --argjson calibration true --argjson arms "[[]]" --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$tokenizer") \
    -f "$grade/score.jq" "$out/cases.json" | jq -s . > "$out/rows.json"
jq -e '
  map(. as $row | .actual as $a | .expect as $e |
    {id,checks:({exact:$a.literal_exact,physical:$a.fourth_release.physical_through_period,
       literal:$a.fourth_release.matched_through_period,contradictory:$a.fourth_release.contradictory_source,
       wrong_period:$a.fourth_release.wrong_period,early_divergence:$a.fourth_release.early_divergence,
       first_wrong:$a.first_wrong_token.offset,first_wrong_source:$a.first_wrong_source.offset,
       missing_eos:$a.eos.missing,early_eos:$a.eos.early,late_eos:$a.eos.late,extra_token:$a.eos.extra_token}
       | with_entries(select(.key as $key | $e|has($key))) == $e)}) |
  if length==8 and all(.[];.checks) then . else error(tostring) end
' "$out/rows.json" > "$out/check.json"
(cd "$out" && sha256sum cases.json rows.json check.json > CALIBRATION.sha256)
