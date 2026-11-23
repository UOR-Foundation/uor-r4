#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
previous="$store/20261123-codex-uniqueoperands"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
test ! -e historical.check
test ! -e historical-inputs.sha256
stage=$(mktemp -d "$PWD/historical.XXXXXX")
(cd "$previous/grade" && sha256sum --strict --quiet -c FIT.sha256)
(cd "$previous/results" && awk '$2=="unique.json"' raw.sha256 | sha256sum --strict -c -)
jq -c '.cases |= (group_by([.condition,.carrier,.expected_tuple.relation,.expected_tuple.target]) |
  map(.[0:2]) | add)' "$previous/grade/packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids|map(select($ids[.id]!=null))' "$previous/results/unique.json" > "$stage/raw.json"
(cd "$previous/grade" && jq -ec -L . --arg arm unique --slurpfile packet "$stage/packet.json" \
  --slurpfile pieces "$pieces" -f score.jq "$stage/raw.json") > "$stage/predecessor.json"
score=(jq -ec -L . --arg arm baseline --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" -f score.jq)
"${score[@]}" "$stage/raw.json" > "$stage/current.json"
jq -c 'map(.arms[] |= del(.release_step,.release_successor,.direct_retry_evidence))' "$stage/current.json" > "$stage/current.normalized"
cmp "$stage/predecessor.json" "$stage/current.normalized"

jq '([range(length) as $i | select(.[$i].baseline.passes[-1].role_handoff.pending_action.opportunity!=null) | $i]
    | first) as $i |
   .[$i].baseline |= (
    .passes[-1].role_handoff.pending_action.opportunity as $g |
    .passes[-1].steps[$g.second_period.index].source=$g.first_period.source |
    .steps[$g.second_period.index].source=$g.first_period.source)' "$stage/raw.json" > "$stage/bad-period.json"
if "${score[@]}" "$stage/bad-period.json" > "$stage/bad-period.score" 2> "$stage/bad-period.stderr"; then
  echo 'Accepted the same period token at the wrong original source address' >&2
  exit 1
fi
grep -F 'actual addressed second period or branch' "$stage/bad-period.stderr"
sha256sum "$previous/results/raw.sha256" "$previous/grade/FIT.sha256" \
  "$stage/packet.json" "$stage/raw.json" "$stage/predecessor.json" "$stage/current.normalized" \
  "$stage/bad-period.json" "$stage/bad-period.stderr" > historical-inputs.sha256
{
  jq -r '"Matched \(length) historical unique rows including \([.[].arms[]]|length) attempts."' "$stage/current.json"
  printf '%s\n' 'Original-source period corruption rejected despite unchanged emitted token.'
} > historical.check
cat historical.check
