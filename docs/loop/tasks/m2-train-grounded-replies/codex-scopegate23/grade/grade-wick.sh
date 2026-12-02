#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
results="${2:-$root/results}"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
test ! -e READBACK.sha256
stage=$(mktemp -d "$PWD/scored.XXXXXX")
sha256sum --strict -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 > "$stage/postrun-fit.check"
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > "$stage/postrun-raw.check"
cmp dispatch-inputs.sha256 <(head -n5 "$results/inputs.sha256")
cmp "$results/prior.json" "$results/baseline.json"
printf '%s\n' 'All prior and baseline output bytes match.' > "$stage/baseline-parity.check"

{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior baseline native allow block; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > "$stage/chronology.check"

files=()
for arm in baseline native allow block; do
  files+=("$stage/$arm.json")
  jq -ecf score.jq --arg arm "$arm" --slurpfile packet packet.json --slurpfile pieces "$pieces" \
    "$results/$arm.json" > "$stage/$arm.json"
done
jq -escf join.jq --slurpfile packet packet.json "${files[@]}" > "$stage/joined.json"
jq -ef summary.jq "$stage/joined.json" > "$stage/summary.json"
jq -ef trajectories.jq "$stage/joined.json" > "$stage/trajectories.json"

for item in chronology.check postrun-fit.check postrun-raw.check baseline-parity.check joined.json summary.json trajectories.json; do
  test ! -e "$item"
  cp "$stage/$item" "$item"
done
sha256sum chronology.check postrun-fit.check postrun-raw.check baseline-parity.check joined.json summary.json trajectories.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
chmod a-w chronology.check postrun-fit.check postrun-raw.check baseline-parity.check joined.json summary.json trajectories.json READBACK.sha256
