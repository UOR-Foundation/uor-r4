#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
audit="$run/audit"
results="$run/results"
pieces=$(sed -n '3s/^.*  //p' "$audit/inherited.sha256")
arms=(prior-slot-bind slot-bind pending-reader pending-force-true pending-force-false)
cd "$audit"
(cd "$audit" && sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 inherited.sha256) > postrun-fit.check
(cd "$results" && sha256sum --strict -c inputs.sha256 raw.sha256) > postrun-raw.check
cmp "$results/prior-slot-bind.json" "$results/slot-bind.json"
(
  prior=$(cat FIT.utc)
  for arm in "${arms[@]}"; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ "$prior" < "$start" && "$start" < "$end" ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    prior="$end"
  done
) > chronology.check
mkdir scored
for mode in "${arms[@]:1}"; do
  jq -ecf score.jq --arg mode "$mode" --slurpfile packet packet-checked.json \
    --slurpfile pieces "$pieces" "$results/$mode.json" > "scored/$mode.json"
done
jq -escf combine.jq --slurpfile packet packet-checked.json \
  scored/{slot-bind,pending-reader,pending-force-true,pending-force-false}.json > joined.json
jq -ef summary.jq joined.json > summary.json
sha256sum postrun-fit.check postrun-raw.check chronology.check scored/*.json \
  joined.json summary.json > READBACK.sha256.pending
sha256sum --strict -c READBACK.sha256.pending
chmod a-w READBACK.sha256.pending postrun-fit.check postrun-raw.check chronology.check scored/*.json joined.json summary.json
mv -n READBACK.sha256.pending READBACK.sha256
test ! -e READBACK.sha256.pending
