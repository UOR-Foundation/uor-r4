#!/usr/bin/env bash
# Execute the separately released fit-only state comparison on one leased 4090.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: capture.sh INPUT_BUNDLE RELEASE_JSON RELEASE_SHA GPU_UUID FRESH_RESULT' >&2; exit 64; }
inputs=$(realpath -e "$1")
release=$(realpath -e "$2")
expected=$3
uuid=$4
script=$(realpath -e "$0")
sha() { sha256sum "$1" | cut -d' ' -f1; }
[[ "$expected" =~ ^[a-f0-9]{64}$ && "$uuid" == GPU-* ]]
[[ $(sha "$release") == "$expected" ]]
jq -e --arg uuid "$uuid" --arg script "$(sha "$script")" --arg manifest "$(sha "$inputs/members.sha256")" '
  .gpu_uuid==$uuid and .unit==4383 and .decision=="capture-fit-only" and .lab=="codex" and
  .script_sha256==$script and .bundle_members_sha256==$manifest and
  (.fit_review_sha256|test("^[a-f0-9]{64}$")) and (.sheet_sha256|test("^[a-f0-9]{64}$"))
' "$release" >/dev/null
(cd "$inputs" && sha256sum --strict --status -c members.sha256)
[[ $(sha "$inputs/SHEET.md") == "$(jq -r .sheet_sha256 "$release")" ]]
[[ $(sha "$inputs/FIT.md") == "$(jq -r .fit_review_sha256 "$release")" ]]
out=$(realpath -m "$5")
mkdir "$out"
cd "$out"
cp "$release" GO.json
if [[ "$(hostname -s)" == wick ]]; then
    exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    flock -n 9 || { echo 'occupied Wick lease' >&2; exit 75; }
fi
nvidia-smi -i "$uuid" --query-gpu=name,uuid,compute_cap,driver_version,memory.used --format=csv,noheader,nounits > device.csv
awk -F, -v uuid="$uuid" 'NF!=5 || $1 !~ /RTX 4090/ || $3+0!=8.9 || $5+0>32 {exit 1} {gsub(/^ +| +$/,"",$2); if($2!=uuid) exit 1} END{if(NR!=1) exit 1}' device.csv
[[ -z "$(nvidia-smi -i "$uuid" --query-compute-apps=pid --format=csv,noheader)" ]]
export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1
args=("$inputs/tokenizer.json" "$inputs/messages.jsonl" 3e867f85e9fd569862fa663cc6dba640b321f8734d996f41061565df846f326e "$inputs/manifest.json" "$inputs/model.uorbfy03")
/usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o physical.time "$inputs/capture-cuda" cuda "${args[@]}" "$inputs/serving.sm89.cubin" > physical.jsonl 2> physical.receipt
/usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o portable.time "$inputs/capture-portable" portable "${args[@]}" > portable.jsonl 2> portable.receipt
cmp physical.jsonl portable.jsonl
[[ $(wc -l < physical.jsonl) -eq 287 ]]
sha256sum GO.json device.csv physical.jsonl portable.jsonl physical.receipt portable.receipt physical.time portable.time > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 > COMPLETE
