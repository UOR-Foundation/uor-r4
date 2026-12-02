#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
previous="$store/20261123-codex-cmpowner"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
old_grade="$previous/grade"
raw="$previous/results"
finite="$previous/writer/finite"
cd "$root/grade"
stage=$(mktemp -d "$PWD/historical.XXXXXX")
test ! -e historical.check
test ! -e historical-inputs.sha256

(cd "$old_grade" && sha256sum --strict --quiet -c FIT.sha256 candidate-finite-inputs.sha256)
(cd "$raw" && awk '$2=="owner.json"' raw.sha256 | sha256sum --strict -c -)

jq -c '.cases |= (group_by([.condition,.carrier,.expected_tuple.relation,.expected_tuple.target]) |
  map(.[0:2]) | add)' "$old_grade/packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids|map(select($ids[.id]!=null))' "$raw/owner.json" > "$stage/raw.json"
(cd "$old_grade" && jq -ec -L . --arg arm owner --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces"   -f score.jq "$stage/raw.json") > "$stage/predecessor.json"
score=(jq -ec -L . --arg arm baseline --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" -f score.jq)
"${score[@]}" "$stage/raw.json" > "$stage/current.json"
jq -c 'map(.arms[] |= del(.unique,.candidates[].unique,.intended_candidate.unique))' "$stage/current.json" > "$stage/current.normalized"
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

(cd "$old_grade" && jq -se -L . --slurpfile pieces "$pieces" --slurpfile cases "$finite/cases.json"   --slurpfile strict "$finite/input.json" --slurpfile correct "$finite/correct-addresses.jsonl"   --slurpfile wrong "$finite/wrong-addresses.jsonl" -f candidate-finite.jq   "$finite"/{baseline,owner,supply,both,wrong,owner_wrong}.json) > "$stage/predecessor-finite.json"
jq -e 'length==38 and (map(.signed)|unique)==[false,true]' "$stage/predecessor-finite.json" >/dev/null

sha256sum "$raw/raw.sha256" "$old_grade/FIT.sha256" "$old_grade/candidate-finite-inputs.sha256"   "$stage/packet.json" "$stage/raw.json" "$stage/predecessor.json" "$stage/current.normalized"   "$stage/bad-period.json" "$stage/bad-period.stderr" "$stage/predecessor-finite.json" > historical-inputs.sha256
{
  jq -r '"Matched \(length) historical owner rows including \([.[].arms[]]|length) attempts."' "$stage/current.json"
  printf '%s\n' 'Original-source period corruption rejected despite unchanged emitted token.'     'Predecessor finite reproduced 38 cases across all six arms.'
} > historical.check
cat historical.check
