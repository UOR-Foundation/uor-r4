#!/usr/bin/env bash
# Both fits use the complete original stream. Only the training rival policy changes.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: device.sh INPUTS GO GO_SHA GPU_UUID FRESH_OUT' >&2; exit 64; }
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
inputs=$(realpath -e "$1")
go=$(realpath -e "$2")
uuid=$4
[[ $3 =~ ^[0-9a-f]{64}$ && $(sha "$go") == "$3" && $uuid == GPU-* ]]
jq -e --arg uuid "$uuid" --arg script "$(sha "$0")" --arg members "$(sha "$inputs/members.sha256")" \
    --arg review "$(sha "$inputs/FIT.md")" --arg sheet "$(sha "$inputs/SHEET.md")" \
    '.lab=="codex" and .unit==4385 and .decision=="paired-credit-train-only" and
     .gpu_uuid==$uuid and .script_sha256==$script and .members_sha256==$members and
     .review_sha256==$review and .sheet_sha256==$sheet' "$go" >/dev/null
(cd "$inputs" && sha256sum --strict --status -c members.sha256)
capture=8d9fca4e4efb5dd4bf1c2b25f0c9189da47d97dd74da0383ef4e8c6c9f62014a
schedule=f6ae3c674b0c5af5730c4e856609aee21740028ccf4ce4c58b64f80bc5a7527f
model=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
tokenizer=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
stock=202537a115e088a36e299fb3af4eb5f767fbb989d49bc7a07723580f16177186
rank=066b072b39806948ee05d00b29d94af300f97554092b3d29430e5b3efb013f72
[[ $(sha "$inputs/physical.jsonl") == "$capture" && $(sha "$inputs/fit-schedule.jsonl") == "$schedule" ]]
[[ $(sha "$inputs/stock.cubin") == "$stock" && $(sha "$inputs/rank.cubin") == "$rank" ]]
out=$(realpath -m "$5")
if [[ $(hostname -s) == wick ]]; then
    exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || exit 75
fi
mkdir "$out"
cd "$out"
cp "$go" GO.json
nvidia-smi -i "$uuid" --query-gpu=name,uuid,compute_cap,memory.used,memory.total,driver_version --format=csv,noheader,nounits > device.csv
awk -F, -v id="$uuid" 'NF!=6 || $1 !~ /RTX 4090/ || $3+0!=8.9 || $4+0>32 || $5+0<20000 {exit 1} {gsub(/^ +| +$/,"",$2); if($2!=id) exit 1} END{if(NR!=1) exit 1}' device.csv
processes=$(nvidia-smi -i "$uuid" --query-compute-apps=pid --format=csv,noheader)
[[ -z "$processes" ]]
export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1
reader="$inputs/v3-occurrence-read"
ranks="$inputs/source-rank"
train_image=$(sha "$inputs/train.cubin")
"$reader" image >image.json
jq -e --arg image "$train_image" 'length==4 and .[2]==$image' image.json >/dev/null
"$reader" finite-partner > partner-finite.json
jq -e --arg image "$train_image" '.schema=="uor-r4.v3-occurrence-partner-finite/1" and .native_device_image_sha256[2]==$image and
    (.directions|length)==2 and .invalid_ordinal_refusals==12 and .wrong_source_refusals==6 and
    all(.directions[]; .credit_shifts==[0,4] and .stock_rival_pick!=.rival_pick and .target_pick!=.rival_pick and .gate_sha256!=.reduced_third_gate_sha256)' partner-finite.json >/dev/null
images=("$inputs/stock.cubin" "$stock" "$inputs/rank.cubin" "$rank")
"$ranks" finite "${images[@]}" > rank-finite.json
jq -e '.planted_windows==18 and .exact_candidate_distances==90 and .original_position_checks==15 and .distinct_gate_windows==3' rank-finite.json >/dev/null
fit_input=("$inputs/physical.jsonl" "$capture" "$inputs/fit-schedule.jsonl" "$schedule" "$model" "$tokenizer")
for policy in stock partner; do
    mkdir "$policy"
    command=fit
    [[ $policy == stock ]] || command=fit-partner
    /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$policy/fit.time" "$reader" "$command" "${fit_input[@]}" "$policy/fitted"
    manifest="$policy/fitted/fit.json"
    pin=$(sha "$manifest")
    jq -e --arg capture "$capture" --arg labels "$schedule" --arg image "$train_image" --arg trace "$(sha "$policy/fitted/fit-steps.jsonl")" \
        '.capture_sha256==$capture and .label_sha256==$labels and .fit_trace_sha256==$trace and .native_device_image_sha256[2]==$image and
         .pairs==123 and .updates_per_arm==492 and .head_bytes==12297 and .passes==2' "$manifest" >/dev/null
    for arm in frozen aligned exchanged; do
        /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$policy/$arm.time" "$reader" score "$inputs/physical.jsonl" "$capture" "$manifest" "$pin" "$arm" > "$policy/$arm.jsonl" 2> "$policy/$arm.timing.jsonl"
        if [[ $policy == partner && $arm != frozen ]]; then
            /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$policy/$arm.rank.time" "$ranks" score-reloaded "${images[@]}" "$inputs/physical.jsonl" "$capture" "$manifest" "$pin" "$arm" "$train_image" > "$policy/$arm.ranks.jsonl"
        fi
    done
    if [[ $policy == stock ]]; then
        (cd stock && sha256sum --strict -c "$inputs/stock.sha256") > stock-replay.log
    fi
done
cmp stock/frozen.jsonl partner/frozen.jsonl
find . -type f -print0 | sort -z | xargs -0 sha256sum > "$out.tmp.sha256"
mv "$out.tmp.sha256" members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 > COMPLETE
