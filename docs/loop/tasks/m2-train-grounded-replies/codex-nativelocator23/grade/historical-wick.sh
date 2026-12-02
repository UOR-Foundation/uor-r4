#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
prior="$store/20261123-codex-clause-span"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
stage=$(mktemp -d "$PWD/historical.XXXXXX")
(cd "$prior/results" && sha256sum --strict -c raw.sha256) > "$stage/check"
jq -c '.cases |= (group_by(.location)|map(.[0:8])|add)' "$prior/grade/addressed.json" > "$stage/old-packet.json"
jq -c '.cases |= map(.opening=.roles[0:2] | .address.positional=.address.native | .counterfactual={})' \
  "$stage/old-packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids | map(select($ids[.id]!=null))
' "$prior/results/native.json" > "$stage/raw.json"
jq -ecf "$prior/grade/score.jq" --arg arm native --slurpfile packet "$stage/old-packet.json" \
  --slurpfile pieces "$pieces" "$stage/raw.json" > "$stage/old-score.json"
jq -ecf score.jq --arg arm positional --slurpfile packet "$stage/packet.json" \
  --slurpfile pieces "$pieces" "$stage/raw.json" > "$stage/score.json"
jq -c 'map({id,arms:(.arms|map({first_two,exact_physical,wrong,reply,gate_offset,selected,terminal}))})' \
  "$stage/old-score.json" > "$stage/expected.json"
jq -c 'map({id,arms:(.arms|map({first_two,exact_physical,wrong,reply,gate_offset,selected,terminal}))})' \
  "$stage/score.json" > "$stage/actual.json"
cmp "$stage/expected.json" "$stage/actual.json"
jq -c '.[0].baseline |= (
  .passes[0].role_handoff.pending_action.opportunity.first_period.index as $period |
  .passes[0].steps[$period].source=null | .steps[$period].source=null
)' "$stage/raw.json" > "$stage/bad-source.json"
if jq -ecf score.jq --arg arm positional --slurpfile packet "$stage/packet.json" \
  --slurpfile pieces "$pieces" "$stage/bad-source.json" > "$stage/bad-score.json" 2> "$stage/bad-score.stderr"; then
  echo "Physical scorer accepted a removed period source" >&2
  exit 1
fi
grep -F 'actual addressed second period or branch' "$stage/bad-score.stderr"
printf '%s\n' '16 earlier source-addressed rows: physical opening, exact, first wrong, gate, reader bit, reply and terminal match'
