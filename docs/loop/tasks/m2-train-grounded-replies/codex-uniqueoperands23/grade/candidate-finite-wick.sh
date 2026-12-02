#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
finite="$root/writer/finite"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
stage=$(mktemp -d "$PWD/candidate-finite.XXXXXX")
test ! -e candidate-finite.check
test ! -e candidate-finite-inputs.sha256
(cd "$finite" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
cmp "$finite/prior.json" "$finite/baseline.json"
for path in pending-opening-owner pending-opening-owner-addressed-{correct,wrong}; do
  cmp "$finite/legacy/$path.prior.json" "$finite/legacy/$path.candidate.json"
done
score=(jq -se -L . --slurpfile pieces "$pieces" --slurpfile cases "$finite/cases.json"
 --slurpfile strict "$finite/input.json" -f candidate-finite.jq)
"${score[@]}" "$finite"/{baseline,unique}.json > "$stage/graded.json"
jq -e 'length==16 and (map(.arms[1][-1].status)|unique)==[
  "bound","missing_native_target","multiple_candidates","not_reached","unsupported_qualifier","zero_candidates"]
  and (map(select(.status=="bound") | .signed)|unique)==[false,true]' "$stage/graded.json" >/dev/null

reject() {
  local mutation=$1
  if "${score[@]}" "$finite/baseline.json" "$stage/$mutation.json" > "$stage/$mutation.score" 2> "$stage/$mutation.stderr"; then
    printf 'Accepted corrupted %s finite receipt\n' "$mutation" >&2
    exit 1
  fi
  grep -F 'finite selection status, candidate census or original operand address disagrees' "$stage/$mutation.stderr"
}
# Changing only the selected source retains exact text, native truth and generation.
jq 'map(if .id=="bound-familiar" then
  (.baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[]
    .scope_gate.opening_tuple.unique.selected_referent |=
      (if .==null then . else .span.byte_start+=1 end))
  else . end)' "$finite/unique.json" > "$stage/selected-source.json"
reject selected-source

# An identical relation token sequence at a different address cannot stand in for a missing rival.
jq -e 'map(if .id=="duplicate-relation" then
  (.baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[]
    .scope_gate.opening_tuple.unique.relation_candidates |=
      (if length!=2 then . elif .[0].span.token_ids==.[1].span.token_ids and .[0].span!=.[1].span
       then .[1]=.[0] else error("fixture must contain the same token IDs at two coordinates") end))
  else . end)' "$finite/unique.json" > "$stage/rival-source.json"
reject rival-source
jq 'map(if .id=="duplicate-referent" then
  (.baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[]
    .scope_gate.opening_tuple.unique.referent_candidates |=
    (if length>1 then unique_by(.value) else . end))
  else . end)' "$finite/unique.json" > "$stage/collapsed-rival.json"
reject collapsed-rival

sha256sum "$finite"/{cases.json,input.json,finite.sha256,inputs.sha256,prior.json,baseline.json,unique.json} \
  "$stage/graded.json" "$stage"/{selected-source,rival-source,collapsed-rival}.{json,stderr} > candidate-finite-inputs.sha256
{
  jq -r '"Independently graded \(length) candidate finite cases with \([.[].arms[][]]|length) attempts."' "$stage/graded.json"
  printf '%s\n' 'Corrupted selection with unchanged token IDs, truth, and generation rejected.' \
    'Same-token address substitution at equal multiplicity and collapse by referent value rejected.' \
    'Predecessor owner and both predecessor addressed controls replay byte-identically.'
} > candidate-finite.check
cat candidate-finite.check
