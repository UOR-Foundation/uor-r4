#!/bin/bash
set -euo pipefail
umask 077
export CUDA_DISABLE_PTX_JIT=1
out=/workspace/opening-head-feasibility
mkdir -m700 "$out"
finish() {
    rc=$?
    trap - EXIT
    cd "$out"
    printf '%s\n' "$rc" > status
    if ((rc == 0)); then touch COMPLETE; fi
    find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
    exit "$rc"
}
trap finish EXIT
exec > "$out/stdout" 2> "$out/stderr"
cd /root/c4367
test "$(nvidia-smi --query-gpu=name,compute_cap --format=csv,noheader)" = 'NVIDIA GeForce RTX 4090, 8.9'
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version,memory.total --format=csv > "$out/device.csv"
sha256sum --strict -c device.sha256 > "$out/intake.log"
./readout-v2 gpu-calibration serving.sm89.cubin historical.json base.uorbfy03 > "$out/serving-calibration.json"
./factorial-reader prompts.jsonl serving.sm89.cubin active.uorbfy03 "$out/gpu"
test "$(wc -l < "$out/gpu/rows.jsonl")" = 8
