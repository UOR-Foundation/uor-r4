#!/usr/bin/env bash
# Verify a terminal run from the sealed inputs and recompute its public outcomes.
set -euo pipefail
[[ $# == 5 ]] || { echo 'usage: verify.sh GO GO_SHA FRESH_GRADER PERMUTATION_SOURCE NEW_RESULT' >&2; exit 2; }
go=$1
sha(){ sha256sum "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
r=$(dirname "$(dirname "$go")")
out=$r/run-v1
new=$5
here=$(cd "$(dirname "$0")" && pwd)
[[ $(sha "$go") == "$2" && $(cat "$out/exit-code") == 0 ]]
[[ $(sha "$4") == fc708151b1d40de01bc9e010dfa688c3fe34a7bc03b3aa22d397ed52ab307431 ]]
jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$out"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c ../run-v1-members.sha256)
panel=$(dirname "$(pin truth)")
mkdir "$new"
"$3" "$panel" 32 "$out/frozen/ordinary" "$out/single/ordinary" "$out/crossed/ordinary" "$new/grade.json"
cmp "$new/grade.json" "$out/grade.json"
jq -f "$here/summary.jq" "$new/grade.json" > "$new/ordinary.json"
for arm in frozen single crossed; do
  dir=$out/$arm
  ck=$(pin parent)
  if [[ $arm != frozen ]]; then ck=$dir/fit/checkpoint.bin; fi
  digest=$(sha "$ck")
  jq -e --arg ck "$digest" --arg c "$(sha "$dir/ordinary/capture.jsonl")" '.checkpoint_sha256==$ck and .ordinary_capture_sha256==$c and .rows==88 and .stock_self_fed_cuda_matches' "$dir/parity.json" >/dev/null
  [[ $(sha "$dir/conditional/features.jsonl") == $(jq -er .feature_tape_sha256 "$dir/conditional/teacher.json") ]]
  jq -n --arg arm "$arm" --argjson position_count 252 --slurpfile teacher "$dir/conditional/teacher.json" \
    --slurpfile grade "$new/grade.json" --slurpfile joins "$panel/joins.jsonl" --slurpfile perm "$4" \
    --slurpfile features "$dir/conditional/features.jsonl" --slurpfile ordinary "$dir/ordinary/capture.jsonl" \
    -f "$here/../codex-4407/diagnose.jq" > "$new/$arm.json"
done
jq -s . "$new/"{frozen,single,crossed}.json > "$new/elections.json"
jq -s 'map({checkpoint_sha256,rows,state_boundaries,stock_self_fed_cuda_matches,ordinary_capture_sha256,projection_sha256,stock_cubin_sha256})' "$out/"{frozen,single,crossed}/parity.json > "$new/parity.json"
