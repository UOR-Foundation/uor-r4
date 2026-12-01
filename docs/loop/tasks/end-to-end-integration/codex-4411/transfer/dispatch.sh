#!/usr/bin/env bash
# The registered panel is the first code to read the held source after FIT and device admission.
set -euo pipefail
umask 077
export LC_ALL=C
script=$(dirname "$(realpath "$0")")
source "$script/release-lib.sh"
[[ $# == 4 ]] || fail 'usage: dispatch.sh GO GO_SHA INDEPENDENT_FIT FIT_SHA'
[[ $(hostname -s) == wick ]] || fail 'Wick is required'
go=$(realpath "$1")
fit=$(realpath "$3")
[[ $(sha "$go") == "$2" && $(sha "$fit") == "$4" &&
   $(sha "$0") == "$(pin dispatch)" && $(sha "$script/release-lib.sh") == "$(pin lib)" ]]
grep -Fx "GO SHA-256 $2" "$fit" >/dev/null
grep -Fx "SHEET SHA-256 $(pin sheet)" "$fit" >/dev/null
grep -Fx "TRAIN GRADE SHA-256 $(pin train_grade)" "$fit" >/dev/null
grep -Fx "HELD MEMBERS SHA-256 $held_members_sha" "$fit" >/dev/null
grep -Fx 'Disposition: PASS for the 4411 ordinary transfer scoring.' "$fit" >/dev/null
jq -e --arg gpu "$gpu" '.schema=="uor-r4.4411-transfer-go/1" and .cohort=="transfer" and
                       .groups==50 and .replies==200 and .cap==32 and .gpu==$gpu' "$go" >/dev/null
out=$(fresh_child run "$(jq -er '.run_root' "$go")")
verify_go_pins
verify_train_origin "$(pin train_seal)"
verify_train_bindings
[[ $(path train_grade) == "$train/grade.json" && $(path held_source) == "$held/transfer.jsonl" &&
   $(pin held_source) == "$(verify_transfer_custody)" ]]
cmp "$(path train_regrade)" "$train/grade.json"

exec 9<>/tmp/uor-r4-wick-gpu0.lock
flock -n 9 || fail 'Wick GPU lock is held'
export CUDA_VISIBLE_DEVICES="$gpu" CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT UOR_4406_VERIFIED_CHECKPOINT
device=$(nvidia-smi -i "$gpu" --query-gpu=uuid,name,compute_cap --format=csv,noheader,nounits)
[[ $device == "$gpu, NVIDIA GeForce RTX 4090, 8.9" ]]
[[ -z $(nvidia-smi -i "$gpu" --query-compute-apps=pid --format=csv,noheader,nounits) ]]
[[ $(findmnt -rn -o FSTYPE --target "$stage") == zfs ]]
available=$(df -PB1 "$stage" | awk 'END {print $4}')
[[ $available =~ ^[0-9]+$ && $available -ge 1073741824 ]] || fail 'insufficient Wick ZFS space'
mkdir "$out"
date -u +%FT%TZ > "$out/STARTED"
record_exit(){
    local rc=$?
    date -u +%FT%TZ > "$out/ENDED"
    printf '%s\n' "$rc" > "$out/exit-code"
}
trap record_exit EXIT
cp "$go" "$out/authorization.go.json"
cp "$fit" "$out/authorization.fit.md"
printf '%s\n' "$device" > "$out/device.txt"
printf '%s  %s\n' "$2" "$out" > "$out/unseal-intent.txt"
claim="$stage/transfer-unseal.claim"
(set -o noclobber; cat "$out/unseal-intent.txt" > "$claim") ||
    fail 'a transfer unseal was already attempted'

panel=$(path panel)
tokenizer=$(path tokenizer)
packet="$out/packet"
"$panel" build-transfer "$tokenizer" "$(dirname "$(path projection)")" "$(path train_grade)" \
    "$(pin train_grade)" "$(path held_source)" "$(pin held_source)" "$packet"
(cd "$packet"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)
jq -e '.cohort=="transfer" and .groups==50 and .reply_examples==200 and .early_late_edits==[25,25]' \
    "$packet/census.json" >/dev/null
projection="$packet/projection.json"
projection_sha=$(sha "$projection")
probes="$out/probes.jsonl"
jq -c '.rows[]|{id,prefix}' "$projection" > "$probes"
[[ $(wc -l < "$probes") == 200 ]]
probes_sha=$(sha "$probes")

for arm in "${arms[@]}"; do
    dir="$out/$arm"
    mkdir "$dir"
    model=$(path "$arm")
    identity=$(pin "$arm")
    export UOR_4406_VERIFIED_CHECKPOINT="$identity"
    capgo="$dir/capture-go.json"
    jq -n --arg driver "$(pin capture)" --arg cp "$identity" --arg req "$probes_sha" \
        --arg stock "$(pin stock)" --arg observer "$(pin observer)" --arg gpu "$gpu" '
        {schema:"uor-r4.4409-tail-pkm-capture/1",source:"814b5012eee76def3496ff8a497fef5aa4d53c0e",
         driver_sha256:$driver,gpu_uuid:$gpu,requests_sha256:$req,checkpoint_sha256:$cp,stock_sha256:$stock,
         observer_sha256:$observer}' > "$capgo"
    "$(path capture)" capture "$capgo" "$(sha "$capgo")" "$probes" "$model" "$(path stock)" \
        "$(path observer)" "$dir/recurrent-trace.jsonl"
    "$(path portable)" parity "$model" "$identity" "$probes" "$probes_sha" "$dir/recurrent-trace.jsonl" \
        "$(sha "$dir/recurrent-trace.jsonl")" > "$dir/recurrent-parity.json"
    jq -e --arg cp "$identity" --arg req "$probes_sha" '.rows==200 and .checkpoint_sha256==$cp and
        .requests_sha256==$req and .original_id_carry_shift_match==true' "$dir/recurrent-parity.json" >/dev/null
    args=("$model" "$identity" "$tokenizer" "$projection" "$projection_sha" 32)
    "$(path client)" ordinary "${args[@]}" "$(path chat)" "$dir/ordinary"
    "$(path client)" parity "${args[@]}" "$(path stock)" "$(pin stock)" "$dir/ordinary/capture.jsonl" \
        > "$dir/free-parity.json"
    jq -e --arg cp "$identity" --arg proj "$projection_sha" '.rows==200 and .checkpoint_sha256==$cp and
        .projection_sha256==$proj and .stock_self_fed_cuda_matches==true' "$dir/free-parity.json" >/dev/null
done

"$panel" grade "$tokenizer" transfer "$packet" "$out/frozen/ordinary" "$out/write/ordinary" \
    "$out/query/ordinary" "$out/joint/ordinary" "$out/exchanged/ordinary" "$out/grade.json"
jq -e --arg proj "$projection_sha" '.cohort=="transfer" and .article_groups==50 and
    .projection_sha256==$proj and (.transfer_pass|type=="boolean")' "$out/grade.json" >/dev/null
verify_go_pins
date -u +%FT%TZ > "$out/ENDED"
printf '0\n' > "$out/exit-code"
(
    cd "$out"
    find . -type f ! -path ./members.sha256 ! -path ./SEALED -print0 | sort -z | xargs -0 sha256sum > members.sha256
    sha256sum --strict --quiet -c members.sha256
    sha256sum members.sha256 > SEALED
)
trap - EXIT
