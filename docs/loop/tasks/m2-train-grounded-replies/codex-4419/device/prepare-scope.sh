#!/usr/bin/env bash
# Run on Wick. Print a proposed GO to stdout without granting FIT or launching a model.
set -euo pipefail
umask 077

[[ $# == 5 ]] || { echo 'usage: prepare-scope.sh STAGE ORDER SHEET CROSSED_RECEIPT NEW_OUTPUT' >&2; exit 2; }
runs=/mnt/plexpool/uor-r4-corpus/runs
stage=$(realpath "$1")
order=$(realpath "$2")
sheet=$(realpath "$3")
crossed=$(realpath "$4")
out=$5
parent="$runs/codex-4418-writer-run-pod63229579-v6"

[[ $(dirname "$stage") == "$runs" && $(basename "$stage") == private-4419-cross-device.* ]]
[[ $(dirname "$out") == "$runs" && $(basename "$out") == codex-4419-writer-cross-cold-gpu-* && ! -e $out ]]
(cd "$stage" && sha256sum --strict --status -c members.sha256)

pin() {
    local path digest
    path=$(realpath "$1")
    digest=$(sha256sum "$path" | cut -d ' ' -f 1)
    jq -n --arg path "$path" --arg sha256 "$digest" '{path:$path,sha256:$sha256}'
}

# Identify device 0 using only the driver diagnostic. The runner checks the
# CUDA-visible device and raw UUID independently before loading a cubin.
gpu=$(nvidia-smi -i 0 --query-gpu=name,uuid,compute_cap --format=csv,noheader)
[[ $gpu =~ ^NVIDIA\ GeForce\ RTX\ 4090,\ GPU-([0-9a-f-]+),\ 8\.9$ ]]
gpu_uuid=${BASH_REMATCH[1]//-/}
[[ $gpu_uuid =~ ^[0-9a-f]{32}$ ]]

jq -e '
    .schema == "uor-r4.4419-crossed-bundles/1"
    and .physical_fit_members_sha256 == "e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07"
    and (.bundles | length == 4)
' "$crossed" >/dev/null
bundles=$(jq -c '[.bundles[] | {seed,train_arm,serve_mode,
    parent_bundle:{path:.parent_path,sha256:.parent_bundle_sha256},
    bundle:{path,sha256}}]' "$crossed")

jq -n --arg gpu_uuid "$gpu_uuid" --arg out "$out" --argjson bundles "$bundles" \
    --argjson binary "$(pin "$stage/uor-source-writer-cross-device")" \
    --argjson stage_members "$(pin "$stage/members.sha256")" \
    --argjson order "$(pin "$order")" --argjson sheet "$(pin "$sheet")" \
    --argjson p4 "$(pin "$runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11")" \
    --argjson tokenizer "$(pin "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json")" \
    --argjson blind "$(pin "$runs/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl")" \
    --argjson fit_result "$(pin "$parent/fit.json")" \
    --argjson fit_members "$(pin "$parent/members.sha256")" '{
        schema:"uor-r4.4419-physical-cross-cold-go/1",decision:"GO",author:"codex",
        gpu_uuid_hex:$gpu_uuid,prior_fit_gpu_uuid_hex:"673377324b39416013849dd0c4730815",out:$out,
        $binary,$stage_members,$order,$sheet,$p4,$tokenizer,$fit_result,$fit_members,$blind,$bundles
    }'
