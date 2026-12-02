#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
previous="$store/20261123-codex-predtuple"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
old_grade="$previous/grade"
raw="$previous/results"
finite="$previous/writer/finite"
cd "$root/grade"
stage=$(mktemp -d "$PWD/historical.XXXXXX")
test ! -e historical.check
test ! -e historical-inputs.sha256

(cd "$old_grade" && sha256sum --strict --quiet -c FIT.sha256 finite-inputs.sha256)
cd "$raw"
awk '$2=="native.json"' raw.sha256 | sha256sum --strict -c -
cd "$root/grade"

jq -c '.cases |= (group_by([.condition,.carrier,.expected_tuple.relation,.expected_tuple.target])
  | map(.[0:2]) | add)' "$old_grade/packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids|map(select($ids[.id]!=null))' "$raw/native.json" > "$stage/raw.json"
(cd "$old_grade" && jq -ec -L . --arg arm native --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" \
  -f score.jq "$stage/raw.json") > "$stage/predecessor.json"
score=(jq -ec -L . --arg arm baseline --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" -f score.jq)
"${score[@]}" "$stage/raw.json" > "$stage/current.json"
for file in predecessor current; do
  jq -c 'map({id,arms:(.arms|map({first_two,exact,exact_physical,wrong,reply,gate_offset,selected,terminal,
    consumption,prefix,tuple:(.tuple|del(.supplied,.addressed))}))})' "$stage/$file.json" > "$stage/$file.normalized"
done
cmp "$stage/predecessor.normalized" "$stage/current.normalized"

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

jq 'def tuples: .[].baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[].scope_gate.opening_tuple;
    select(any(tuples; .relation=="exactly" and .target==3)) |
    tuples |= (if .relation=="exactly" and .target==3 then .target=1 else . end)' \
  "$stage/raw.json" > "$stage/bad-label.json"
test -s "$stage/bad-label.json"
if "${score[@]}" "$stage/bad-label.json" > "$stage/bad-label.score" 2> "$stage/bad-label.stderr"; then
  echo 'Accepted a wrong lexical target with the same Boolean' >&2
  exit 1
fi
grep -F 'typed label has no agreeing lexical source' "$stage/bad-label.stderr"

(cd "$old_grade" && jq -se -L . --slurpfile expected "$finite/cases.json" --slurpfile strict "$finite/finite-input.json" \
  --slurpfile pieces "$pieces" -f finite.jq "$finite/pending-scope-gate.json" "$finite/pending-opening-tuple.json" \
  "$finite"/pending-opening-{eq,ge}-{1,2,3}.json) > "$stage/finite-reference.json"
jq -e 'length==12 and (map({relation,target})|unique|length)==6' "$stage/finite-reference.json"
sha256sum score.jq tuple.jq "$raw/raw.sha256" "$old_grade/FIT.sha256" "$old_grade/finite-inputs.sha256" \
  "$stage/packet.json" "$stage/raw.json" "$stage/predecessor.normalized" "$stage/current.normalized" \
  "$stage/bad-period.stderr" "$stage/bad-label.stderr" "$stage/finite-reference.json" > historical-inputs.sha256
{
  jq -r '"Matched \(length) historical rows including \([.[].arms[]]|length) attempts."' "$stage/current.json"
  printf '%s\n' 'Original-source period corruption and same-truth lexical target corruption rejected.' \
    'Twelve predecessor finite cases reproduced both signs, all comparison targets, gate decisions and original copy addresses.'
} > historical.check
cat historical.check
