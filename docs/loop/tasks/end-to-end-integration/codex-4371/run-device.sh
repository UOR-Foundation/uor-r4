#!/usr/bin/env bash
set -euo pipefail
umask 077
export CUDA_DISABLE_PTX_JIT=1

arm=${1:-}
[[ "$arm" == zero || "$arm" == paired ]]
out=/workspace/matched-human-weights
mkdir -m700 "$out"
sampler=
finish() {
    local rc=$? manifest
    trap - EXIT
    if [[ -n "$sampler" ]]; then
        kill "$sampler" 2>/dev/null || true
        wait "$sampler" 2>/dev/null || true
    fi
    cd "$out"
    date -u +%FT%TZ > finished.txt
    printf '%s\n' "$rc" > status
    if (( rc == 0 )); then touch COMPLETE; fi
    manifest=$(mktemp /workspace/.matched-human-weights-members.XXXXXXXX)
    find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > "$manifest"
    mv "$manifest" members.sha256
    exit "$rc"
}
trap finish EXIT
exec > "$out/stdout" 2> "$out/stderr"
date -u +%FT%TZ > "$out/started.txt"
cd /root/c4371
sha256sum --strict -c device.sha256 > "$out/intake.log"
mode=$(jq -er --arg arm "$arm" 'select(.arm==$arm) | .evaluation' run-plan.json)
[[ "$mode" == inline || "$mode" == separate ]]
[[ "$(nvidia-smi --query-gpu=name,compute_cap --format=csv,noheader)" == 'NVIDIA GeForce RTX 4090, 8.9' ]]
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version --format=csv > "$out/device.csv"
nvidia-smi --query-gpu=timestamp,memory.used,memory.free,utilization.gpu --format=csv --loop-ms=1000 > "$out/sampled-device.csv" &
sampler=$!

./matched-human-train "$arm" base.uorbfy03 paired.sm89.cubin . "$out/train" > "$out/train-endpoint.json"
test -s "$out/train-endpoint.json"
grep -Fxq 0089 "$out/train/LATEST"
test -f "$out/train/steps/0089/model.uorbfy03"
if [[ "$mode" == inline ]]; then
    final=$(jq -er '.model_sha256' "$out/train/steps/0089/receipt.json")
    [[ "$final" =~ ^[a-f0-9]{64}$ ]]
    printf '%s  %s\n' "$final" "$out/train/steps/0089/model.uorbfy03" | sha256sum --strict -c -
    ./matched-human-eval gpu train.jsonl role-and-source.jsonl serving.sm89.cubin         "$out/train/steps/0089/model.uorbfy03" "$final" "$arm" "$out/eval"
    test -s "$out/eval/rows.jsonl"
    test -s "$out/eval/report.json"
fi
jq -n --arg arm "$arm" --arg evaluation "$mode"     '{arm:$arm,training_endpoint:"train/steps/0089/model.uorbfy03",evaluation:$evaluation}' > "$out/scope.json"
