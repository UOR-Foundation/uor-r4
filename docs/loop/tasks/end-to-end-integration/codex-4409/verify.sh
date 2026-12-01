#!/usr/bin/env bash
# Regrade and verify saved CUDA receipts, checkpoints, and transcripts without executing a model.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: verify.sh GO GO_SHA RUN REPLY_READBACK NEW_RESULT' >&2; exit 2; }
go=$1
run=$3
readback=$4
new=$5
here=$(cd "$(dirname "$0")" && pwd)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
[[ $(sha "$go") == "$2" && $(jq -er .schema "$go") == uor-r4.4409-pkm-go/1 ]]
[[ $(cat "$run/exit-code") == 0 ]]
jq -er '.pins[] | .sha256+"  "+.path' "$go" | sha256sum --strict --quiet -c -
members="$run/../$(basename "$run")-members.sha256"
[[ $(sha "$members") == "$(cut -d' ' -f1 "$run/SEALED")" ]]
(cd "$run"; sha256sum --strict --quiet -c "../$(basename "$run")-members.sha256")
sha256sum --strict --quiet -c "$run/authorization.sha256"
[[ $(awk 'NR==2 { print $1 }' "$run/authorization.sha256") == "$2" ]]
cmp "$run/preflight.json" "$(path preflight)"

packet=$(dirname "$(path truth)")
parent=$(path parent)
tokenizer=$(path tokenizer)
tokenizer_pin=$(pin tokenizer)
mkdir "$new"
"$(path grader)" "$packet" 32 "$run/frozen/ordinary" "$run/head/ordinary" "$run/pkm/ordinary" "$new/prior-grader-labels.json"
cmp "$new/prior-grader-labels.json" "$run/prior-grader-labels.json"
jq -f "$(path grade_labels)" "$new/prior-grader-labels.json" > "$new/grade.json"
cmp "$new/grade.json" "$run/grade.json"
jq -f "$(path summary)" "$new/grade.json" > "$new/ordinary-full.json"
cmp "$new/ordinary-full.json" "$run/ordinary.json"
"$readback" tokens "$tokenizer" "$tokenizer_pin" > "$new/token-pieces.json"
jq --slurpfile tokens "$new/token-pieces.json" -f "$here/outcome.jq" "$new/grade.json" > "$new/ordinary.json"

jq -n --slurpfile frozen "$run/frozen/train-trace.jsonl" --slurpfile head "$run/head/train-trace.jsonl" \
  --slurpfile pkm "$run/pkm/train-trace.jsonl" -f "$(path trace_filter)" > "$new/trace.json"
cmp "$new/trace.json" "$run/trace.json"
jq -e '.boundaries==108 and .changed_read>0 and .all_prior_state_equal and .head_features_equal' "$new/trace.json" >/dev/null

gpu=$(awk -F, 'NR==2 { print $1 }' "$run/device.csv")
for arm in frozen head pkm; do
  dir=$run/$arm
  ck=$parent
  if [[ $arm != frozen ]]; then ck=$dir/fit/checkpoint.bin; fi
  actual=$(sha "$ck")
  "$(path weights)" "$arm" "$parent" "$ck" > "$new/$arm.weights.json"
  cmp "$new/$arm.weights.json" "$dir/weights.json"
  jq -e --arg arm "$arm" --arg ck "$actual" '.sha256==$ck and .arm==$arm' "$new/$arm.weights.json" >/dev/null
  if [[ $arm != frozen ]]; then
    jq -e --arg ck "$actual" --arg stock "$(pin stock)" \
      '.checkpoint_sha256==$ck and .loaded_cubin_sha256==$stock and .optimizer_steps==256
       and .supervised_original_ids==27648 and .frozen_serialized_bytes_and_moments' "$dir/fit/summary.json" >/dev/null
  fi
  jq -e --arg ck "$actual" --arg stock "$(pin stock)" --arg observer "$(pin observer)" \
    --arg driver "$(pin capture)" --arg train "$(pin train_requests)" --arg gpu "$gpu" \
    '.schema=="uor-r4.4409-tail-pkm-capture/1" and .checkpoint_sha256==$ck
     and .stock_sha256==$stock and .observer_sha256==$observer and .driver_sha256==$driver
     and .requests_sha256==$train and .gpu_uuid==$gpu' "$dir/trace-go.json" >/dev/null
  jq -e --arg ck "$actual" --arg req "$(pin train_requests)" --arg raw "$(sha "$dir/train-trace.jsonl")" \
    '.schema=="uor-r4.4409-tail-pkm-parity/1" and .checkpoint_sha256==$ck and .requests_sha256==$req
     and .physical_sha256==$raw and .rows==108 and .route_slot_score_weight_comparisons==62208
     and .tail_word_comparisons==774144 and .original_id_carry_shift_match' "$dir/train-parity.json" >/dev/null
  "$readback" check "$tokenizer" "$tokenizer_pin" "$(path projection)" "$dir/ordinary" "$actual" > "$new/$arm.transcript.json"
  jq -e --arg ck "$actual" --arg proj "$(pin projection)" --arg stock "$(pin stock)" \
    --slurpfile transcript "$new/$arm.transcript.json" \
    '.rows==88 and .checkpoint_sha256==$ck and .projection_sha256==$proj and .stock_cubin_sha256==$stock
     and .ordinary_capture_sha256==$transcript[0].capture_sha256
     and .state_boundaries==$transcript[0].state_boundaries and .stock_self_fed_cuda_matches' "$dir/free-parity.json" >/dev/null
  jq -n --arg arm "$arm" --arg weights "$(sha "$new/$arm.weights.json")" \
    --arg trace_go "$(sha "$dir/trace-go.json")" --slurpfile train "$dir/train-parity.json" \
    --slurpfile free "$dir/free-parity.json" --slurpfile transcript "$new/$arm.transcript.json" \
    '{arm:$arm,weights_audit_sha256:$weights,training_trace_go_sha256:$trace_go,
      training_parity:$train[0],ordinary_parity:$free[0],ordinary_transcripts:$transcript[0]}' > "$new/$arm.parity.json"
done
jq -s --arg go "$2" --arg members "$(sha "$members")" --arg grade "$(sha "$new/grade.json")" \
  --arg outcome "$(sha "$new/ordinary.json")" --arg gpu "$gpu" --slurpfile training "$new/trace.json" \
  '{schema:"uor-r4.4409-cold-readback/1",go_sha256:$go,run_manifest_sha256:$members,
    grade_sha256:$grade,ordinary_outcome_sha256:$outcome,gpu_uuid:$gpu,
    training_trace_summary:$training[0],arms:.}' "$new/"{frozen,head,pkm}.parity.json > "$new/parity.json"
