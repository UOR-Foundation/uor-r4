#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
audit="$run/audit"
results="$run/results"
pieces=$(sed -n '3s/^.*  //p' "$audit/inherited.sha256")
arms=(prior-pending-inferred pending-inferred slot-bind slot-job slot-home)

(cd "$audit" && sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 inherited.sha256) > "$audit/postrun-fit.check"
(cd "$results" && sha256sum --strict -c inputs.sha256 raw.sha256) > "$audit/postrun-raw.check"
(cd "$run/grade" && sha256sum --strict -c grade.sha256) > "$audit/postrun-grade.check"
cmp "$results/prior-pending-inferred.json" "$results/pending-inferred.json"
(
  prior=$(cat "$audit/FIT.utc")
  for arm in "${arms[@]}"; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ "$prior" < "$start" && "$start" < "$end" ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    prior="$end"
  done
) > "$audit/chronology.check"
mkdir "$audit/scored"
cd "$audit"
for arm in "${arms[@]:1}"; do
  jq -ecf score.jq --arg mode "$arm" --slurpfile packet packet-checked.json \
    --slurpfile pieces "$pieces" "$results/$arm.json" > "scored/$arm.json"
done
jq -esf combine.jq --slurpfile packet packet-checked.json \
  scored/{pending-inferred,slot-bind,slot-job,slot-home}.json > joined.json
jq -ef summary-v2.jq joined.json > summary.json
jq -esf state-parity.jq "$results"/{pending-inferred,slot-bind,slot-job,slot-home}.json > state-parity.json
jq -esf compare-primary.jq "$run/grade/paired.json" joined.json > primary-parity.json
jq -e 'length==6 and all(.[];.cases==512 and .mismatches==[])' primary-parity.json >/dev/null
sha256sum summary-v2.jq readback-v2-wick.sh postrun-fit.check postrun-raw.check postrun-grade.check chronology.check scored/*.json joined.json \
  summary.json state-parity.json primary-parity.json "$run/grade/paired.json" > READBACK.sha256
sha256sum --strict -c READBACK.sha256
