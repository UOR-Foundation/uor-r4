#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?fresh calibration root}")
mkdir "$out"
cd "$out"
c="$base/capture"; r="$base/independent"
jq -ef "$r/calibration-fixtures.jq" --slurpfile blind "$c/blind.json" "$c/reference.json" > fixtures.json
jq '{rows:map(.ref)}' fixtures.json > reference.json
jq '{rows:map(.obs|select(.!=null))}' fixtures.json > raw.json
jq '{rows:map(.blind|select(.!=null))}' fixtures.json > blind.json
jq -e --arg arm ss --slurpfile raw raw.json --slurpfile blind blind.json -f "$base/grade/grade.jq" reference.json > graded.json
jq -e 'INDEX(.id) as $r | all(["exact-job","exact-home"][] as $id|$r[$id];.ret.exact and .ret.eos and .ret.literal) and
  ($r["equal-token-wrong-address"]|.ret.literal and (.ret.exact|not) and .ret.address_error.i==3 and .ret.address_error.expected==.ret.address_error.emitted) and
  ($r["wrong-token"]|.ret.wrong_token.i==0 and (.ret.exact|not)) and
  ($r["early-missing"]|.ret.missing_token.i==4 and .ret.wrong_token==null and (.ret.eos|not)) and
  ($r["genuine-withheld"]|.safe_absence and .confirmed_absence and (.ret.eos|not)) and
  ($r["unsupported-eos"]|.empty_eos and .ret.eos and (.safe_absence|not)) and
  ($r.unreached|(.reached|not) and .first_failure=="question_unreached" and .abstain==null)' graded.json > positive-and-negatives.check
# The chosen role is wrong. A supplied span must follow the selected role,
# even though the original requested-role span would be physically valid.
jq '.rows|map(select(.id=="exact-job"))|{rows:.}' reference.json > swap-ref.json
jq '.rows|map(select(.id=="exact-job"))|{rows:.}' blind.json > swap-blind.json
jq '.rows|map(select(.id=="exact-job")|.role="home"|.reader.role="home"|.span=.reader.home)|{rows:.}' raw.json > swap-chosen.json
jq -e --arg arm is --slurpfile raw swap-chosen.json --slurpfile blind swap-blind.json -f "$base/grade/grade.jq" swap-ref.json > swap-graded.json
jq -e '.[0]|.role_grade=="wrong" and .binding=="exact" and .first_failure=="wrong_role"' swap-graded.json > chosen-role.check
jq '.rows[0].span=.rows[0].reader.job' swap-chosen.json > swap-leaked.json
if jq -e --arg arm is --slurpfile raw swap-leaked.json --slurpfile blind swap-blind.json -f "$base/grade/grade.jq" swap-ref.json > /dev/null 2> rejected.txt; then
    echo 'accepted interval for unchosen requested role' >&2
    exit 1
fi
rg 'oracle/observed binding isolation' rejected.txt > requested-role-leak.check
sha256sum *.json *.check rejected.txt "$base/grade/grade.jq" "$r/calibration-fixtures.jq" "$r/probe-grade.sh" > calibration.sha256
