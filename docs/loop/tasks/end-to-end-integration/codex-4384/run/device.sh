#!/usr/bin/env bash
# Run label-blind only, under the owning lab's exclusive 4090 lease.
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: device.sh INPUTS GO GO_SHA GPU_UUID FRESH_OUT' >&2; exit 64; }
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
inputs=$(realpath -e "$1")
go=$(realpath -e "$2")
uuid=$4
[[ $3 =~ ^[0-9a-f]{64}$ && $(sha "$go") == "$3" && $uuid == GPU-* ]]
jq -e --arg uuid "$uuid" --arg script "$(sha "$0")" --arg members "$(sha "$inputs/members.sha256")" \
    '.unit==4384 and .lab=="codex" and .decision=="frozen-fit-rank-only" and
     .gpu_uuid==$uuid and .script_sha256==$script and .members_sha256==$members' "$go" >/dev/null
(cd "$inputs" && sha256sum --strict --status -c members.sha256)
[[ $(sha "$inputs/FIT.md") == "$(jq -er .review_sha256 "$go")" && $(sha "$inputs/SHEET.md") == "$(jq -er .sheet_sha256 "$go")" ]]
stock=202537a115e088a36e299fb3af4eb5f767fbb989d49bc7a07723580f16177186
capture=8d9fca4e4efb5dd4bf1c2b25f0c9189da47d97dd74da0383ef4e8c6c9f62014a
manifest=bac81ca7534d89015de9d646082d5120fb7c20e78889fce57c738448314a1d3b
rank=$(sha "$inputs/rank.cubin")
[[ $(sha "$inputs/stock.cubin") == "$stock" && $(sha "$inputs/fit.json") == "$manifest" && $(sha "$inputs/physical.jsonl") == "$capture" ]]
[[ $(sha "$inputs/source-rank") == "$(jq -er .reader_sha256 "$go")" && $rank == "$(jq -er .rank_cubin_sha256 "$go")" ]]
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
[[ -z $(nvidia-smi -i "$uuid" --query-compute-apps=pid --format=csv,noheader) ]]
export CUDA_VISIBLE_DEVICES="$uuid" CUDA_DISABLE_PTX_JIT=1
images=("$inputs/stock.cubin" "$stock" "$inputs/rank.cubin" "$rank")
"$inputs/source-rank" finite "${images[@]}" > finite.json 2> finite.log
jq -e '.planted_windows==18 and .exact_candidate_distances==90 and .original_position_checks==15 and
  .distinct_gate_windows==3' finite.json >/dev/null
for arm in frozen aligned exchanged; do
    /usr/bin/time -f 'elapsed_s=%e\npeak_host_kib=%M' -o "$arm.time" "$inputs/source-rank" score "${images[@]}" \
      "$inputs/physical.jsonl" "$capture" "$inputs/fit.json" "$manifest" "$arm" > "$arm.jsonl" 2> "$arm.log"
    [[ $(wc -l < "$arm.jsonl") -eq 287 ]]
done
sha256sum GO.json device.csv finite.json finite.log {frozen,aligned,exchanged}.{jsonl,time,log} > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 > COMPLETE
