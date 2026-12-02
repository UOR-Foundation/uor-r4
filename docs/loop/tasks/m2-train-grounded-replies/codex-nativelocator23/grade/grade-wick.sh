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
cmp "$results/prior.json" "$results/positional.json"

{
  last=$(cat FIT.utc)
  printf 'FIT %s\n' "$last"
  for arm in prior positional content command other; do
    start=$(cat "$results/$arm.start.utc")
    end=$(cat "$results/$arm.end.utc")
    [[ $last < $start && $start < $end ]]
    test ! -s "$results/$arm.stderr"
    printf '%s %s %s\n' "$arm" "$start" "$end"
    last=$end
  done
} > chronology.check

stage=$(mktemp -d "$PWD/scored.XXXXXX")
pids=()
files=()
for arm in positional content command other; do
  files+=("$stage/$arm.json")
  jq -ecf score.jq --arg arm "$arm" --slurpfile packet packet.json --slurpfile pieces "$pieces" \
    "$results/$arm.json" > "$stage/$arm.json" &
  pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done
jq -escf join.jq --slurpfile packet packet.json "${files[@]}" > "$stage/joined.json"
jq -ef summary.jq "$stage/joined.json" > "$stage/summary.json"
for spec in 'early other' 'late command'; do
  read -r location arm <<< "$spec"
  for stream in positional "$arm"; do
    jq -c --arg location "$location" --slurpfile packet packet.json '
      ($packet[0].cases|INDEX(.id)) as $cases | .[] | select($cases[.id].position==$location)
    ' "$results/$stream.json" > "$stage/$location-$stream.jsonl"
    test "$(wc -l < "$stage/$location-$stream.jsonl")" -eq 576
  done
  cmp "$stage/$location-positional.jsonl" "$stage/$location-$arm.jsonl"
  printf '%s positional == %s (576 complete raw rows)\n' "$location" "$arm"
done > "$stage/aligned-control.check"

jq -e --slurpfile joined "$stage/joined.json" --slurpfile command "$results/command.json" \
  --slurpfile other "$results/other.json" '
  def omit_locator:
    .baseline.passes |= map(.role_handoff.pending_action.reader_inference |= del(.locator));
  ($joined[0]|INDEX(.id)) as $grades |
  {command:($command[0]|INDEX(.id)),other:($other[0]|INDEX(.id))} as $forced |
  [ .[] | .id as $id | $grades[$id] as $grade | ($grade.locator|map(.selected_arm)|unique) as $arms |
    select(($arms|length)==1 and $arms[0]!=null) |
    {id:$id,condition:$grade.condition,position:$grade.position,
     same:(omit_locator==$forced[$arms[0]][$id])} ] |
  group_by([.condition,.position]) | map({condition:.[0].condition,position:.[0].position,rows:length,
    same:(map(select(.same))|length),diverged:[.[]|select(.same|not)|.id]})
' "$results/content.json" > "$stage/unique-trajectory.json"

for item in joined.json summary.json aligned-control.check unique-trajectory.json; do
  test ! -e "$item"
  cp "$stage/$item" "$item"
done
sha256sum chronology.check postrun-fit.check postrun-raw.check joined.json summary.json aligned-control.check \
  unique-trajectory.json > READBACK.sha256
sha256sum --strict -c READBACK.sha256
chmod a-w READBACK.sha256 chronology.check summary.json aligned-control.check
