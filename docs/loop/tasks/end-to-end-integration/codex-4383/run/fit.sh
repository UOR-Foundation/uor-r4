#!/usr/bin/env bash
# Run only with an exclusive project GPU lease. No holdout enters this bundle.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: fit.sh INPUT_BUNDLE RELEASE_JSON RELEASE_SHA GPU_UUID FRESH_RESULT' >&2; exit 64; }
inputs=$(realpath -e "$1")
release=$(realpath -e "$2")
uuid=$4
out=$(realpath -m "$5")
sha(){ sha256sum "$1" | cut -d' ' -f1; }
[[ $3 =~ ^[a-f0-9]{64}$ && $(sha "$release") == "$3" && $uuid == GPU-* ]]
(cd "$inputs" && sha256sum --strict --status -c members.sha256)
jq -e --arg script "$(sha "$0")" --arg bundle "$(sha "$inputs/members.sha256")" \
    --arg fit "$(sha "$inputs/FIT.md")" --arg sheet "$(sha "$inputs/SHEET.md")" \
    --arg capture "$(sha "$inputs/physical.jsonl")" --arg binary "$(sha "$inputs/v3-occurrence-read")" \
    --arg uuid "$uuid" '
    .unit==4383 and .lab=="codex" and .decision=="fit-and-score-train-only" and
    .gpu_uuid==$uuid and .script_sha256==$script and .bundle_members_sha256==$bundle and
    .fit_review_sha256==$fit and .sheet_sha256==$sheet and .capture_sha256==$capture and .reader_sha256==$binary' "$release" >/dev/null
if [[ $(hostname -s) == wick ]]; then
    exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || exit 75
fi
mkdir "$out"
cd "$out"
cp "$release" GO.json
nvidia-smi -i "$uuid" --query-gpu=name,uuid,compute_cap,memory.used,memory.total,driver_version --format=csv,noheader,nounits > device.csv
awk -F, -v id="$uuid" 'NF!=6 || $1 !~ /RTX 4090/ || $3+0!=8.9 || $4+0>32 || $5+0<20000 {exit 1} {gsub(/^ +| +$/,"",$2); if($2!=id) exit 1} END{if(NR!=1) exit 1}' device.csv
[[ -z $(nvidia-smi -i "$uuid" --query-compute-apps=pid --format=csv,noheader) ]]
export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1
reader=$inputs/v3-occurrence-read
capture=$inputs/physical.jsonl
capsha=$(jq -r .capture_sha256 GO.json)
schedule=f6ae3c674b0c5af5730c4e856609aee21740028ccf4ce4c58b64f80bc5a7527f
model=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
tok=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
"$reader" image > image.json
jq -e 'length==4 and .[2]=="202537a115e088a36e299fb3af4eb5f767fbb989d49bc7a07723580f16177186"' image.json >/dev/null
"$inputs/device-fixture" --ignored --exact tests::device_matches_cold_replay_and_multiwindow_margin_update > fixture.log 2>&1
grep -F '1 passed; 0 failed' fixture.log >/dev/null
/usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o fit.time "$reader" fit "$capture" "$capsha" "$inputs/fit-schedule.jsonl" "$schedule" "$model" "$tok" fitted
jq -e --arg cap "$capsha" --arg labels "$schedule" --arg trace "$(sha fitted/fit-steps.jsonl)" '
    .capture_sha256==$cap and .label_sha256==$labels and .fit_trace_sha256==$trace and
    .pairs==123 and .updates_per_arm==492 and .head_bytes==12297 and .passes==2' fitted/fit.json >/dev/null
for arm in frozen aligned exchanged; do
    /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$arm.time" "$reader" score "$capture" "$capsha" fitted/fit.json "$(sha fitted/fit.json)" "$arm" > "$arm.jsonl" 2> "$arm.timings.jsonl"
    [[ $(wc -l < "$arm.jsonl") == 287 ]]
done
find . -type f -print0 | sort -z | xargs -0 sha256sum > "$out.tmp.sha256"
mv "$out.tmp.sha256" members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 > COMPLETE
