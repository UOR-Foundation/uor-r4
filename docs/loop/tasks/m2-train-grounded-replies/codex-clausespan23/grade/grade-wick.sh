#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
results="$root/results"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
test ! -e READBACK.sha256
sha256sum --strict -c FIT.sha256 inherited.sha256 dispatch-inputs.sha256 > postrun-fit.check
(cd "$results" && sha256sum --strict -c raw.sha256 inputs.sha256) > postrun-raw.check
cmp dispatch-inputs.sha256 <(head -n7 "$results/inputs.sha256")
cmp "$results/prior.json" "$results/native.json"

{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior native correct neutral; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > chronology.check

stage=$(mktemp -d "$PWD/scored.XXXXXX")
files=()
for arm in native correct neutral; do
  files+=("$stage/$arm.json")
  jq -ecf score.jq --arg arm "$arm" --slurpfile packet addressed.json --slurpfile pieces "$pieces" \
    "$results/$arm.json" > "$stage/$arm.json"
done
jq -escf join.jq --slurpfile packet addressed.json "${files[@]}" > "$stage/joined.json"
jq -ef summary.jq "$stage/joined.json" > "$stage/summary.json"

# Check the full original raw rows, including data outside the physical scorer's projection.
for spec in 'early neutral' 'late correct'; do
  read -r location arm <<< "$spec"
  for stream in native "$arm"; do
    jq -c --arg location "$location" --slurpfile packet addressed.json '
      ($packet[0].cases|INDEX(.id)) as $cases | .[] | select($cases[.id].location==$location)
    ' "$results/$stream.json" > "$stage/$location-$stream.jsonl"
    test "$(wc -l < "$stage/$location-$stream.jsonl")" -eq 512
  done
  cmp "$stage/$location-native.jsonl" "$stage/$location-$arm.jsonl"
  printf '%s native == %s (512 complete raw rows)\n' "$location" "$arm"
done > "$stage/aligned-control.check"

for item in joined.json summary.json aligned-control.check; do
  test ! -e "$item"
  cp "$stage/$item" "$item"
done
sha256sum chronology.check postrun-fit.check postrun-raw.check joined.json summary.json aligned-control.check > READBACK.sha256
sha256sum --strict -c READBACK.sha256
chmod a-w READBACK.sha256 chronology.check summary.json aligned-control.check
