#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
audit="$run/audit"
results="$run/results"
strict=$(sed -n '4s/^.*  //p' "$audit/dispatch-inputs.sha256")
pieces=$(sed -n '1s/^.*  //p' "$audit/token-pieces.sha256")
arms=(prior-relation-veto relation-veto pending-none pending-job pending-inferred)

(cd "$audit" && sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 token-pieces.sha256) > "$audit/postrun-fit.check"
(cd "$results" && sha256sum --strict -c inputs.sha256 raw.sha256) > "$audit/postrun-raw.check"
cmp "$results/prior-relation-veto.json" "$results/relation-veto.json"
(
  fit_time=$(cat "$audit/FIT.utc")
  prior="$fit_time"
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
for arm in "${arms[@]}"; do
  jq -ecf "$audit/score.jq" --arg mode "${arm#prior-}" --slurpfile strict "$strict" \
    --slurpfile packet "$audit/packet-checked.json" --slurpfile pieces "$pieces" \
    "$results/$arm.json" > "$audit/scored/$arm.json"
done
cd "$audit"
cmp scored/prior-relation-veto.json scored/relation-veto.json
jq -esf join.jq scored/{relation-veto,pending-none,pending-job,pending-inferred}.json > joined.json
jq -ef summary.jq joined.json > summary.json
jq -esf compare-primary.jq "$run/grade/paired.json" joined.json > primary-parity.json
sha256sum postrun-fit.check postrun-raw.check chronology.check scored/*.json joined.json summary.json primary-parity.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
