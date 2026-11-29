#!/usr/bin/env bash
# Run once from a sealed pre-registration. Fitted arms share all inputs except the applied update mask.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: run-wick.sh GO GO_SHA FIT FIT_SHA NEW_RUN' >&2; exit 2; }
go=$1
fit=$3
out=$5
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
validate(){ jq -er '.pins[] | .sha256+"  "+.path' "$go" | sha256sum --quiet --strict -c -; }
[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" ]]
[[ $(jq -er .schema "$go") == uor-r4.4409-pkm-go/1 && $(sha "$0") == "$(pin dispatch)" ]]
rg -Fx "GO SHA-256 $2" "$fit" >/dev/null
rg -Fx "ORDER SHA-256 $(pin order)" "$fit" >/dev/null
rg -Fx 'Disposition: PASS for the 4409 matched native trial.' "$fit" >/dev/null
validate
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
finish(){ rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"; }
trap finish EXIT
sha256sum "$fit" "$go" > "$out/authorization.sha256"
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT UOR_4406_VERIFIED_CHECKPOINT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version --format=csv > "$out/device.csv"
parent=$(path parent)
model_for(){ if [[ $1 == frozen ]]; then echo "$parent"; else echo "$out/$1/fit/checkpoint.bin"; fi; }
trainer=$(path trainer)
audit=$(path weights)
"$trainer" preflight "$parent" "$(path train_requests)" "$(path train_targets)" > "$out/preflight.json"
cmp "$out/preflight.json" "$(path preflight)"
jq -e '.negative_zero_mask_unchanged and .negative_zero_rate_unchanged and .final_bank_gpu_rust_gradient_bit_parity and
       (.effective_delta_words_key_a_key_b_values|all(.>0))' "$(path finite)" >/dev/null
mkdir "$out/frozen"
"$audit" frozen "$parent" "$parent" > "$out/frozen/weights.json"
for arm in pkm head; do
    mkdir "$out/$arm"
    echo "$(date -u +%FT%TZ) fit-$arm"
    "$trainer" "fit-$arm" "$parent" "$(path train_requests)" "$(path train_targets)" "$out/$arm/fit" > "$out/$arm/fit.log"
    model=$(model_for "$arm")
    "$audit" "$arm" "$parent" "$model" > "$out/$arm/weights.json"
    jq -es 'length == 256 and .[0].step==1 and .[-1].step==256 and all(.[]; .supervised_original_ids==108) and (.[0].actual_changed_words_per_slice|all(.>0))' "$out/$arm/fit/sweeps.jsonl" >/dev/null
    jq -e --arg actual "$(sha "$model")" --arg native "$(pin stock)" '
      .effective_delta_words_per_slice as $d | ($d|length)>=2 and ($d|all(.>0)) and .optimizer_steps == 256 and .supervised_original_ids == 27648 and .loaded_cubin_sha256 == $native and
      .checkpoint_sha256 == $actual and .frozen_serialized_bytes_and_moments and
      .optimizer_lr_q8 == 2048 and .weight_decay == 0 and .eos_weight_multiplier == 1' "$out/$arm/fit/summary.json" >/dev/null
done
for arm in frozen head pkm; do
    model=$(model_for "$arm")
    identity=$(sha "$model")
    export UOR_4406_VERIFIED_CHECKPOINT="$identity"
    echo "$(date -u +%FT%TZ) trace-$arm"
    target="$out/$arm"
    capture_go="$target/trace-go.json"
    jq -n --arg driver "$(pin capture)" --arg cp "$identity" --arg req "$(pin train_requests)" --arg stock "$(pin stock)" \
        --arg observer "$(pin observer)" --arg gpu "$CUDA_VISIBLE_DEVICES" \
        '{schema:"uor-r4.4409-tail-pkm-capture/1",source:"814b5012eee76def3496ff8a497fef5aa4d53c0e",
        driver_sha256:$driver,gpu_uuid:$gpu,requests_sha256:$req,checkpoint_sha256:$cp,stock_sha256:$stock,observer_sha256:$observer}' > "$capture_go"
    trace=("$capture_go" "$(sha "$capture_go")" "$(path train_requests)" "$model" "$(path stock)" "$(path observer)")
    "$(path capture)" capture "${trace[@]}" "$target/train-trace.jsonl"
    "$(path portable)" parity "$model" "$identity" "$(path train_requests)" "$(pin train_requests)" \
        "$target/train-trace.jsonl" "$(sha "$target/train-trace.jsonl")" > "$target/train-parity.json"
done
jq -n --slurpfile frozen "$out/frozen/train-trace.jsonl" --slurpfile head "$out/head/train-trace.jsonl" --slurpfile pkm "$out/pkm/train-trace.jsonl" -f "$(path trace_filter)" > "$out/trace.json"
jq -e '.changed_read > 0 and .all_prior_state_equal and .head_features_equal' "$out/trace.json" >/dev/null
for arm in frozen head pkm; do
    model=$(model_for "$arm")
    identity=$(sha "$model")
    export UOR_4406_VERIFIED_CHECKPOINT="$identity"
    target="$out/$arm"
    echo "$(date -u +%FT%TZ) ordinary-$arm"
    args=("$model" "$identity" "$(path tokenizer)" "$(path projection)" "$(pin projection)" 32)
    "$(path client)" ordinary "${args[@]}" "$(path chat)" "$target/ordinary"
    "$(path client)" parity "${args[@]}" "$(path stock)" "$(pin stock)" "$target/ordinary/capture.jsonl" > "$target/free-parity.json"
    jq -e --arg cp "$identity" --arg proj "$(pin projection)" \
        '.rows == 88 and .checkpoint_sha256 == $cp and .projection_sha256 == $proj and .stock_self_fed_cuda_matches' "$target/free-parity.json" >/dev/null
done
"$(path grader)" "$(dirname "$(path truth)")" 32 "$out/frozen/ordinary" "$out/head/ordinary" "$out/pkm/ordinary" "$out/prior-grader-labels.json"
jq -f "$(path grade_labels)" "$out/prior-grader-labels.json" > "$out/grade.json"
jq -f "$(path summary)" "$out/grade.json" > "$out/ordinary.json"
validate
(cd "$out"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > "../$(basename "$out")-members.sha256")
(cd "$out"; sha256sum --strict --quiet -c "../$(basename "$out")-members.sha256")
sha256sum "$out/../$(basename "$out")-members.sha256" > "$out/SEALED"
