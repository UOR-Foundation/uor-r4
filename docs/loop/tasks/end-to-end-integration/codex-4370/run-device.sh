#!/usr/bin/env bash
set -euo pipefail
umask 077
export CUDA_DISABLE_PTX_JIT=1
out=/workspace/paired-human-capacity
mkdir -m700 "$out"
sampler=
finish() {
    rc=$?
    trap - EXIT
    if [[ -n $sampler ]]; then kill "$sampler" 2>/dev/null || true; wait "$sampler" 2>/dev/null || true; fi
    cd "$out"
    echo "$rc" > status
    if (( rc == 0 )); then touch COMPLETE; fi
    # The output manifest is explicitly excluded from the input list.
    # shellcheck disable=SC2094
    find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
    exit "$rc"
}
trap finish EXIT
exec > "$out/stdout" 2> "$out/stderr"
cd /root/c4370
sha256sum --strict -c device.sha256 > "$out/intake.log"
test "$(nvidia-smi --query-gpu=name,compute_cap --format=csv,noheader)" = 'NVIDIA GeForce RTX 4090, 8.9'
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version,memory.free,memory.total --format=csv > "$out/device.csv"
./paired-human-capacity --check-input receipt.json tokens.u16le mask.u8 > "$out/input-check.json"
nvidia-smi --query-gpu=timestamp,uuid,memory.used,memory.free,utilization.gpu --format=csv -l 1 > "$out/sampled-device.csv" &
sampler=$!
date -u +'%FT%TZ' > "$out/start.txt"
./paired-human-capacity base.uorbfy03 paired.sm89.cubin receipt.json tokens.u16le mask.u8 > "$out/capacity.json"
date -u +'%FT%TZ' > "$out/end.txt"
test -s "$out/capacity.json"
