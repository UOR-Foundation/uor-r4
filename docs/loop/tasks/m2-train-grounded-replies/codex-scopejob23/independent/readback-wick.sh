#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?diagnostic run root required}")
store=$(dirname "$run")
audit="$run/audit"
results="$run/results"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$audit"
test ! -e READBACK.sha256
sha256sum --strict -c FIT.sha256 dispatch-inputs.sha256 inherited.sha256 > postrun-fit.check
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > postrun-raw.check
cmp dispatch-inputs.sha256 <(head -n4 "$results/inputs.sha256")
cmp "$results/prior-pending-reader.json" "$results/pending-reader.json"

modes=(pending-reader pending-scope pending-job-ref pending-scope-job pending-force-true pending-force-false slot-bind)
{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior-pending-reader "${modes[@]}"; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > chronology.check

mkdir -p scored
files=()
for arm in "${modes[@]}"; do
  files+=("scored/$arm.json")
  jq -ecf score.jq --arg mode "$arm" --slurpfile packet packet-checked.json \
    --slurpfile pieces "$pieces" "$results/$arm.json" > "scored/$arm.json"
done
jq -escf combine.jq --slurpfile packet packet-checked.json "${files[@]}" > joined.json
jq -ef summary.jq joined.json > summary.json
jq -esf compare-primary.jq "$run/grade/paired.json" joined.json > primary-parity.json
jq -e 'all(.[]; (.mismatches|length)==0)' primary-parity.json >/dev/null
sha256sum "$run/grade/paired.json" > PRIMARY.sha256
sha256sum chronology.check postrun-fit.check postrun-raw.check scored/*.json \
  joined.json summary.json primary-parity.json PRIMARY.sha256 > READBACK.sha256
sha256sum --strict -c READBACK.sha256 PRIMARY.sha256
chmod a-w READBACK.sha256 PRIMARY.sha256 chronology.check summary.json primary-parity.json
