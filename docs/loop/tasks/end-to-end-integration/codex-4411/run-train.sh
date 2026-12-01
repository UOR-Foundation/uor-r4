#!/usr/bin/env bash
# Run only on TRAIN. The separate transfer release is conditional on the signed training grade.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: run-train.sh GO GO_SHA FIT FIT_SHA NEW_OUTPUT' >&2; exit 2; }
go=$1; fit=$3; out=$5
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
path(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
pin(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
verify(){ jq -er '.pins[]|.sha256+"  "+.path' "$go" | sha256sum --strict --quiet -c -; }
[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" && $(sha "$0") == "$(pin dispatch)" ]]
jq -e '.schema=="uor-r4.4411-train-go/1" and .cohort=="train" and .groups==24 and .epochs==32 and
    .gpu=="GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"' "$go" >/dev/null
rg -Fx "GO SHA-256 $2" "$fit" >/dev/null
rg -Fx "ORDER SHA-256 $(pin order)" "$fit" >/dev/null
rg -Fx 'Disposition: PASS for the 4411 TRAIN fits and ordinary TRAIN scoring.' "$fit" >/dev/null
verify
[[ $(jq -er '.cohort' "$(path census)") == train ]]
jq -e '.groups==24 and .reply_examples==96 and .eos_per_pass==96' "$(path census)" >/dev/null
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
finish(){ rc=$?; date -u +%FT%TZ > "$out/ENDED"; echo "$rc" > "$out/exit-code"; }
trap finish EXIT
sha256sum "$go" "$fit" > "$out/authorization.sha256"
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT UOR_4406_VERIFIED_CHECKPOINT
exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
nvidia-smi -i "$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,name,driver_version,memory.total --format=csv > "$out/device.csv"
trainer=$(path trainer)
parent=$(path parent)
"$trainer" preflight "$(path aligned)" "$(pin aligned)" "$(path exchanged)" "$(pin exchanged)" > "$out/preflight.json"
cmp "$out/preflight.json" "$(path preflight)"
jq -e '.supervised_ids_per_epoch==654 and .steps==768 and .checked_target_exchange' "$out/preflight.json" >/dev/null
sha256sum --strict --quiet -c "$(path source_build_members)"
expected=$(jq -er '.supervised_ids_per_epoch*32' "$out/preflight.json")
for arm in frozen write query joint exchanged; do
    dir="$out/$arm"
    mkdir "$dir"
    model=$parent
    if [[ $arm != frozen ]]; then
        mask=$arm; tape=aligned
        if [[ $arm == exchanged ]]; then mask=joint; tape=exchanged; fi
        "$trainer" fit "$parent" "$mask" "$(path "$tape")" "$(pin "$tape")" "$dir/fit" > "$dir/fit.log"
        model="$dir/fit/checkpoint.bin"
        jq -e --arg sha "$(sha "$model")" --arg arm "$mask" --argjson expected "$expected" '
            .arm==$arm and .finite==false and .checkpoint_sha256==$sha and .steps==768 and
            .supervised_ids==$expected and .artifact_bytes==21734468 and .protected_bytes_and_moments_verified' "$dir/fit/summary.json" >/dev/null
        jq -es --argjson expected "$expected" 'length==768 and ([.[].supervised_ids]|add)==$expected' "$dir/fit/steps.jsonl" >/dev/null
    fi
    identity=$(sha "$model")
    export UOR_4406_VERIFIED_CHECKPOINT="$identity"
    printf '%s\n' "$identity" > "$dir/checkpoint.sha256"
    capgo="$dir/capture-go.json"
    jq -n --arg driver "$(pin capture)" --arg cp "$identity" --arg req "$(pin probes)" --arg stock "$(pin stock)" --arg observer "$(pin observer)" --arg gpu "$CUDA_VISIBLE_DEVICES" '
      {schema:"uor-r4.4409-tail-pkm-capture/1",source:"814b5012eee76def3496ff8a497fef5aa4d53c0e",driver_sha256:$driver,gpu_uuid:$gpu,requests_sha256:$req,checkpoint_sha256:$cp,stock_sha256:$stock,observer_sha256:$observer}' > "$capgo"
    "$(path capture)" capture "$capgo" "$(sha "$capgo")" "$(path probes)" "$model" "$(path stock)" "$(path observer)" "$dir/recurrent-trace.jsonl"
    "$(path portable)" parity "$model" "$identity" "$(path probes)" "$(pin probes)" "$dir/recurrent-trace.jsonl" "$(sha "$dir/recurrent-trace.jsonl")" > "$dir/recurrent-parity.json"
    args=("$model" "$identity" "$(path tokenizer)" "$(path projection)" "$(pin projection)" 32)
    "$(path client)" ordinary "${args[@]}" "$(path chat)" "$dir/ordinary"
    "$(path client)" parity "${args[@]}" "$(path stock)" "$(pin stock)" "$dir/ordinary/capture.jsonl" > "$dir/free-parity.json"
    jq -e --arg cp "$identity" --arg proj "$(pin projection)" '.rows==96 and .checkpoint_sha256==$cp and .projection_sha256==$proj and .stock_self_fed_cuda_matches' "$dir/free-parity.json" >/dev/null
done
"$(path panel)" grade "$(path tokenizer)" train "$(dirname "$(path projection)")" "$out/frozen/ordinary" "$out/write/ordinary" "$out/query/ordinary" "$out/joint/ordinary" "$out/exchanged/ordinary" "$out/grade.json"
verify
(cd "$out"; find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$out/../$(basename "$out")-members.sha256"
(cd "$out"; sha256sum --strict --quiet -c "../$(basename "$out")-members.sha256")
sha256sum "$out/../$(basename "$out")-members.sha256" > "$out/SEALED"
