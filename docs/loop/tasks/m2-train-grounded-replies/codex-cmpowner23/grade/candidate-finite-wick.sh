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
cmp "$finite/prior.json" "$finite/baseline.json"
raw=("$finite"/{baseline,owner,supply,both,wrong,owner_wrong}.json)
score=(jq -se -L . --slurpfile pieces "$pieces" --slurpfile cases "$finite/cases.json"
  --slurpfile strict "$finite/input.json" --slurpfile correct "$finite/correct-addresses.jsonl"
  --slurpfile wrong "$finite/wrong-addresses.jsonl" -f candidate-finite.jq)
"${score[@]}" "${raw[@]}" > "$stage/graded.json"
jq -e 'any(.[]; .genuine_negation) and any(.[]; .internal_no and (.genuine_negation|not))
  and any(.[]; .wording=="familiar" and .comparison=="exactly")
  and (map(.signed)|unique)==[false,true]' "$stage/graded.json" > "$stage/graded.check"

jq 'def receipts: .[].baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[].scope_gate.comparison_negator_owner;
    select(any(receipts; .!=null)) |
    receipts |= (if .==null then . else .byte_start+=1 end)' "$finite/owner.json" > "$stage/bad-owner.json"
test -s "$stage/bad-owner.json"
if "${score[@]}" "${raw[0]}" "$stage/bad-owner.json" "${raw[@]:2}" +  > "$stage/bad-owner.grade" 2> "$stage/bad-owner.stderr"; then
  echo 'Accepted a corrupted owned comparison byte address' >&2
  exit 1
fi
grep -F 'finite span has a changed token or byte address' "$stage/bad-owner.stderr"

jq 'def receipts: .[].baseline.passes[].role_handoff.pending_action.reader_inference.locator.candidates[].scope_gate.opening_tuple.addressed;
    select(any(receipts; .status=="invalid_span")) |
    receipts |= (if .status=="invalid_span" then .status="bound" else . end)' \
  "$finite/owner_wrong.json" > "$stage/bad-slot.json"
test -s "$stage/bad-slot.json"
if "${score[@]}" "${raw[@]:0:5}" "$stage/bad-slot.json" > "$stage/bad-slot.grade" 2> "$stage/bad-slot.stderr"; then
  echo 'Accepted a wrong-slot receipt mislabeled as bound' >&2
  exit 1
fi
grep -F 'candidate finite supplied receipt disagreed with original or wrong slot' "$stage/bad-slot.stderr"

sha256sum candidate-finite.jq tuple.jq \
  "$finite"/{cases.json,input.json,correct-addresses.jsonl,wrong-addresses.jsonl,prior.json} "${raw[@]}" \
  "$stage/graded.json" "$stage/bad-owner.stderr" "$stage/bad-slot.stderr" > candidate-finite-inputs.sha256
{
  jq -r '"Candidate finite calibration checked \(length) cases across six arms."' "$stage/graded.json"
  printf '%s\n' 'Corrupted owned comparison address and wrong-slot bound label rejected.'
} > candidate-finite.check
cat candidate-finite.check
