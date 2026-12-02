#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
prior="$store/20261123-codex-scope-gate"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
stage=$(mktemp -d "$PWD/historical.XXXXXX")
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
jq -c '.cases |= (group_by([.condition,.position])|map(.[0:4])|add)'   "$prior/grade/packet.json" > "$stage/packet.json"
jq -c --slurpfile p "$stage/packet.json" '
  ($p[0].cases|INDEX(.id)) as $ids|map(select($ids[.id]!=null))'   "$prior/results/native.json" > "$stage/raw.json"
jq -ec --arg arm native --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" \
  -f "$prior/grade/score.jq" "$stage/raw.json" > "$stage/old-score.json"
score=(jq -ec -L . --arg arm baseline --slurpfile packet "$stage/packet.json" --slurpfile pieces "$pieces" -f score.jq)
"${score[@]}" "$stage/raw.json" > "$stage/score.json"
for file in "$stage/old-score.json" "$stage/score.json"; do
  jq -c 'map({id,arms:(.arms|map({first_two,exact_physical,wrong,reply,gate_offset,selected,terminal,consumption}))})' \
    "$file" > "$file.comparable"
done
cmp "$stage/old-score.json.comparable" "$stage/score.json.comparable"

jq '.[0].baseline |= (
  .passes[0].role_handoff.pending_action.opportunity.first_period.index as $period
  | .passes[0].steps[$period].source=null | .steps[$period].source=null)' \
  "$stage/raw.json" > "$stage/bad-source.json"
if "${score[@]}" "$stage/bad-source.json" > "$stage/bad-source.score" 2> "$stage/bad-source.stderr"; then
  echo 'Accepted a corrupted original period source' >&2
  exit 1
fi
grep -F 'actual addressed second period or branch' "$stage/bad-source.stderr"

# The unambiguous truth fixture uses every constant and proves a same-Boolean operand mismatch remains visible.
jq -en -L . 'include "tuple";
  [constant_names[] | arm_tuple(.) | {tuple:.,result:tuple_test(.;2)}] as $truth
  | ($truth|map(.result))==[false,true,false,true,true,false]
    and tuple_test({referent:"opening",relation:"exactly",target:1};2)==
      tuple_test({referent:"opening",relation:"at_least",target:3};2)
    and arm_tuple("eq1")!=arm_tuple("ge3")'

printf '%s\n' 'The predecessor physical replay matched with both original periods, EOS, and first-error offsets.'

cal="$root/writer/calibration"
finite="$root/writer/finite"
(cd "$cal" && sha256sum --strict --quiet -c calibration.sha256)
jq -ce --slurpfile sample "$cal/cases.json" '
  ($sample[0]|INDEX(.id)) as $rows | .cases |= (map(select($rows[.id]!=null))|.[0:20])
  | select((.cases|length)==20)' "$prior/grade/packet.json" > "$stage/sample-packet.json"

files=()
for arm in baseline native eq1 eq2 eq3 ge1 ge2 ge3; do
  case "$arm" in
    baseline) file=sample-after.json ;;
    native) file=pending-opening-tuple.json ;;
    *) file="pending-opening-${arm:0:2}-${arm:2:1}.json" ;;
  esac
  jq -c --slurpfile p "$stage/sample-packet.json" '
    ($p[0].cases|INDEX(.id)) as $ids | map(select($ids[.id]!=null))' "$cal/$file" > "$stage/$arm.raw.json"
  jq -ec -L . --arg arm "$arm" --slurpfile packet "$stage/sample-packet.json" --slurpfile pieces "$pieces" \
    -f score.jq "$stage/$arm.raw.json" > "$stage/$arm.json"
  files+=("$stage/$arm.json")
done
jq -esc -L . --slurpfile packet "$stage/sample-packet.json" -f join.jq "${files[@]}" > "$stage/joined.json"
jq -e -L . -f summary.jq "$stage/joined.json" > "$stage/summary.json"
jq -e '.rows==20 and .fixed_relation[0].total.operative_flips>0
   and .fixed_relation[1].total.trajectory_changes==0 and .fixed_relation[2].total.trajectory_changes==0' \
  "$stage/summary.json"

jq '.[0].baseline.passes[0].role_handoff.pending_action.reader_inference.locator.candidates |=
  map(if .scope_gate.opening_tuple.relation=="exactly" and .scope_gate.opening_tuple.target==3
      then .scope_gate.opening_tuple.target=1 else . end)' "$stage/native.raw.json" > "$stage/bad-label.json"
if jq -ec -L . --arg arm native --slurpfile packet "$stage/sample-packet.json" --slurpfile pieces "$pieces" \
  -f score.jq "$stage/bad-label.json" > "$stage/bad-label.score" 2> "$stage/bad-label.stderr"; then
  echo 'Accepted a wrong target label with the same Boolean' >&2
  exit 1
fi
grep -F 'typed label has no agreeing lexical source' "$stage/bad-label.stderr"

jq -se -L . --slurpfile expected "$finite/cases.json" --slurpfile strict "$finite/finite-input.json" \
  --slurpfile pieces "$pieces" -f finite.jq "$finite/pending-scope-gate.json" "$finite/pending-opening-tuple.json" \
  "$finite"/pending-opening-{eq,ge}-{1,2,3}.json > "$stage/finite.json"
jq -e 'length==12 and (map({relation,target})|unique|length)==6' "$stage/finite.json" > "$stage/finite.check"
test ! -e finite-calibration.json
cp "$stage/finite.json" finite-calibration.json
sha256sum "$finite/cases.json" "$finite/finite-input.json" "$finite/pending-scope-gate.json" "$finite/pending-opening-tuple.json" \
  "$finite"/pending-opening-{eq,ge}-{1,2,3}.json > finite-inputs.sha256
printf '%s\n' 'Six exact source-backed finite tuples checked with both signs, wrong tuple labels and original-source corruption rejected.'
