#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?run root}")
store=$(dirname "$root")
prior="$store/20261123-codex-native-locator"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
stage=$(mktemp -d "$PWD/historical.XXXXXX")
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
jq -c '.cases |= (group_by([.condition,.position])|map(.[0:4])|add)' "$prior/grade/packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids | map(select($ids[.id]!=null))
' "$prior/results/content.json" > "$stage/raw.json"
jq -ecf "$prior/grade/score.jq" --arg arm content --slurpfile packet "$stage/packet.json"   --slurpfile pieces "$pieces" "$stage/raw.json" > "$stage/old-score.json"
jq -ecf score.jq --arg arm baseline --slurpfile packet "$stage/packet.json"   --slurpfile pieces "$pieces" "$stage/raw.json" > "$stage/score.json"
for name in old-score score; do
  jq -c 'map({id,arms:(.arms|map({first_two,exact_physical,wrong,reply,gate_offset,selected,terminal,consumption}))})' \
    "$stage/$name.json" > "$stage/$name.comparable.json"
done
cmp "$stage/old-score.comparable.json" "$stage/score.comparable.json"
for mutation in source consumption; do
  jq -c --arg mutation "$mutation" '
    .[0].baseline |= (
      .passes[0].role_handoff.pending_action.opportunity.first_period.index as $period |
      if $mutation=="source" then .passes[0].steps[$period].source=null | .steps[$period].source=null
      else .passes[0].role_handoff.pending_action.reader_inference.consumption.consumed_bit=false end)
  ' "$stage/raw.json" > "$stage/bad-$mutation.json"
  if jq -ecf score.jq --arg arm baseline --slurpfile packet "$stage/packet.json" \
    --slurpfile pieces "$pieces" "$stage/bad-$mutation.json" > "$stage/bad-$mutation.score" 2> "$stage/bad-$mutation.stderr"; then
    echo "Accepted corrupted predecessor $mutation" >&2
    exit 1
  fi
done
grep -F 'actual addressed second period or branch' "$stage/bad-source.stderr"
grep -F 'wrong consumption receipt' "$stage/bad-consumption.stderr"
printf '%s\n' '16 predecessor rows matched through EOS, and controlled period-source and consumed-bit corruption were rejected.'
