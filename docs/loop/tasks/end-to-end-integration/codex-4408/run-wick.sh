#!/usr/bin/env bash
set -euo pipefail
umask 077

[[ $# == 5 ]] || { echo 'usage: run-wick.sh GO.json GO_SHA256 FIT.md FIT_SHA256 NEW_RUN' >&2; exit 2; }
go=$1
fit=$3
out=$5
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
pin(){ jq -er --arg key "$1" '.pins[$key].sha256' "$go"; }
path(){ jq -er --arg key "$1" '.pins[$key].path' "$go"; }
validate_pins(){ jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -; }

[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" ]]
[[ $(jq -er .schema "$go") == uor-r4.4408-crossed-facts/1 && $(sha "$0") == "$(pin dispatch)" ]]
rg -Fx "GO SHA-256 $2" "$fit" >/dev/null
rg -Fx "ORDER SHA-256 $(pin order)" "$fit" >/dev/null
rg -Fx 'Disposition: PASS for the 4408 crossed-facts trial.' "$fit" >/dev/null
validate_pins
[[ $(cat "$(path differential_exit)") == 0 ]]
[[ $(wc -l < "$(path differential_equality)") == 14 ]]
[[ -s $(path differential_pass) ]]
actual_cubin=$(strings "$(path trainer)" | rg -o '/mnt/plexpool[^ ]*answer-fit\.sm_89\.cubin' | sort -u)
[[ $actual_cubin == "$(path trainer_cubin)" ]]
rg -Fx MUFU.RCP "$(path positive_v3_rejected)" >/dev/null
test ! -s "$(path v4_rejected)"

parent=$(path parent)
parent_pin=$(pin parent)
trainer=$(path trainer)
audit=$(path audit)
client=$(path client)
stock=$(path stock)
projection=$(path projection)
grader=$(path grader)
train_requests=$(path train_requests)
eval_requests=$(path eval_requests)
eval_labels=$(path eval_labels)
no_labels=$(path empty_labels)
train_single=$(path single)
train_crossed=$(path crossed)
[[ ! -s $no_labels ]]
jq -es --slurpfile labels "$eval_labels" '
  length == 252 and
  (([.[].id] | sort | unique) == ([$labels[].id] | sort)) and
  ([$labels[].target] | all(. >= 1 and . < 4096))
' "$eval_requests" >/dev/null
[[ $(wc -l < "$eval_requests") == 252 && $(wc -l < "$eval_labels") == 252 ]]
jq -e '(.rows | length) == 88' "$projection" >/dev/null
jq -e '(.rows | length) == 88 and ([.rows[] | select(.cohort=="guard")] | length) == 32'    "$(path truth)" >/dev/null
jq -es --slurpfile single "$train_single" --slurpfile crossed "$train_crossed" '
  length == 108 and ([.[].id] | unique | length) == 108 and
  (($single | length) == 108 and ($crossed | length) == 108) and
  ([$single[].target] == [$crossed[].target]) and
  (([.[].id] | sort) == ([$crossed[].id] | sort)) and
  (([$single[].id] | group_by(.) | length) == 54) and
  ([$single[].id] | group_by(.) | all(length == 2)) and
  (([.[].id]) as $ids | $single | all(.id as $id | $ids | index($id) != null))
' "$train_requests" >/dev/null

mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
record_exit(){
 local rc=$?
 date -u +%FT%TZ > "$out/ENDED"
 printf '%s\n' "$rc" > "$out/exit-code"
}
trap record_exit EXIT
sha256sum -- "$go" "$fit" "$(path order)" > "$out/authorization.sha256"
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT UOR_4406_VERIFIED_CHECKPOINT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"

record(){ echo "$(date -u +%FT%TZ) $*"; }

capture(){
 local dir=$1 model=$2 model_pin=$3 requests=$4 request_pin=$5
 local g="$dir/features-go.json"
 jq --arg cp "$model_pin" --arg req "$request_pin" '
   .checkpoint_sha256=$cp | .requests_sha256=$req
 ' "$(path feature_go)" > "$g"
 local args=("$g" "$(sha "$g")" "$requests" "$model" "$stock" "$(path feature_cubin)")
 "$(path feature_driver)" preflight "${args[@]}" > "$dir/features-preflight.json"
 "$(path feature_driver)" capture "${args[@]}" "$dir/features.jsonl"
}

record training-capture
mkdir "$out/train"
capture "$out/train" "$parent" "$parent_pin" "$train_requests" "$(pin train_requests)"
[[ $(wc -l < "$out/train/features.jsonl") == 108 ]]
for arm in single crossed; do
 record fit "$arm"
 mkdir "$out/$arm"
 "$trainer" "$parent" "$out/train/features.jsonl" "$(path "$arm")" "$out/$arm/fit"
 model="$out/$arm/fit/checkpoint.bin"
 model_pin=$(sha "$model")
 "$audit" weights "$parent" "$model" > "$out/$arm/weights.json"
 jq -e --arg cp "$model_pin" --arg parent "$parent_pin" '
   .checkpoint_sha256 == $cp and .parent_sha256 == $parent and .only_readout_words_changed
 ' "$out/$arm/weights.json" >/dev/null
 jq -e --arg cp "$model_pin" --arg parent "$parent_pin" --arg cubin "$(pin trainer_cubin)" \
    --arg label "$(pin "$arm")" --arg tape "$(sha "$out/train/features.jsonl")" '
   .input_sha256 == $parent and .output_sha256 == $cp and .cubin_sha256 == $cubin and
   .labels_sha256 == $label and .capture_sha256 == $tape and .sweeps == 256 and .positions == 108 and
   .fitter_revision == "single-election-v4" and .initial_and_final_gpu_raw_dots_match_pinned_host_arithmetic and
   .all_online_rivals_ranks_and_ties_match_score_oracle and .initial_stock_winners_match_capture and .frozen_bytes_verified
 ' "$out/$arm/fit/summary.json" >/dev/null
done

mkdir "$out/frozen"
for arm in frozen single crossed; do
 model="$parent"
 model_pin="$parent_pin"
 if [[ $arm != frozen ]]; then
   model="$out/$arm/fit/checkpoint.bin"
   model_pin=$(jq -er .checkpoint_sha256 "$out/$arm/weights.json")
 fi
 [[ $(sha "$model") == "$model_pin" ]]
 record conditional "$arm"
 mkdir "$out/$arm/conditional"
 capture "$out/$arm/conditional" "$model" "$model_pin" "$eval_requests" "$(pin eval_requests)"
 "$audit" elections "$model" "$eval_requests" "$out/$arm/conditional/features.jsonl" "$eval_labels" "$no_labels" \
    > "$out/$arm/conditional/teacher.json"
 jq -e --arg cp "$model_pin" --arg tape "$(sha "$out/$arm/conditional/features.jsonl")" \
   --slurpfile labels "$eval_labels" '
   .checkpoint_sha256 == $cp and .feature_tape_sha256 == $tape and
   .all_gpu_feature_words_state_and_winners_match and
   (([.teacher[] | {id:.request,target}] | sort_by(.id)) == ($labels | sort_by(.id)))
 ' "$out/$arm/conditional/teacher.json" >/dev/null

 export UOR_4406_VERIFIED_CHECKPOINT="$model_pin"
 record ordinary "$arm"
 args=("$model" "$model_pin" "$(path tokenizer)" "$projection" "$(pin projection)" 32)
 "$client" ordinary "${args[@]}" "$(path chat)" "$out/$arm/ordinary"
 jq -e --arg cp "$model_pin" --arg tokenizer "$(pin tokenizer)" '
   .checkpoint_sha256 == $cp and .tokenizer_sha256 == $tokenizer
 ' "$out/$arm/ordinary/manifest.json" >/dev/null
 [[ $(wc -l < "$out/$arm/ordinary/capture.jsonl") == 88 ]]
 record parity "$arm"
 "$client" parity "${args[@]}" "$stock" "$(pin stock)" "$out/$arm/ordinary/capture.jsonl" > "$out/$arm/parity.json"
 jq -e --arg cp "$model_pin" --arg projection "$(pin projection)" --arg stock "$(pin stock)" '
   .checkpoint_sha256 == $cp and .projection_sha256 == $projection and .stock_cubin_sha256 == $stock and
   .rows == 88 and .stock_self_fed_cuda_matches
 ' "$out/$arm/parity.json" >/dev/null
done

record grading
"$grader" "$(dirname "$(path truth)")" 32 "$out/frozen/ordinary" "$out/single/ordinary" "$out/crossed/ordinary" "$out/grade.json"
validate_pins
(cd "$out"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > ../"$(basename "$out")-members.sha256")
(cd "$out"; sha256sum --strict --quiet -c ../"$(basename "$out")-members.sha256")
sha256sum "$out/../$(basename "$out")-members.sha256" > "$out/SEALED"
