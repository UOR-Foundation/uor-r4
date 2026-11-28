#!/usr/bin/env bash
set -euo pipefail
umask 077
export CUDA_DISABLE_PTX_JIT=1
out=/workspace/paired-opening-adjoint
mkdir -m700 "$out"
finish() {
    rc=$?
    trap - EXIT
    cd "$out"
    echo "$rc" > status
    if (( rc == 0 )); then touch COMPLETE; fi
    find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
    exit "$rc"
}
trap finish EXIT
exec > "$out/stdout" 2> "$out/stderr"
cd /root/c4369
sha256sum --strict -c device.sha256 > "$out/intake.log"
test "$(nvidia-smi --query-gpu=name,compute_cap --format=csv,noheader)" = 'NVIDIA GeForce RTX 4090, 8.9'
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version --format=csv > "$out/device.csv"
sha=$(awk '$2 == "paired.cubin" { print $1 }' device.sha256)
[[ "$sha" =~ ^[0-9a-f]{64}$ ]]
./paired-checker finite base.uorbfy03 paired.cubin "$sha" > "$out/finite.json"
test -s "$out/finite.json"
