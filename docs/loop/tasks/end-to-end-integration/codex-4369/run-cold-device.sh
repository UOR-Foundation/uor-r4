#!/usr/bin/env bash
set -euo pipefail
umask 077
export CUDA_DISABLE_PTX_JIT=1
out=/workspace/paired-opening-cold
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
cd /root/c4369-cold
sha256sum --strict -c device.sha256 > "$out/intake.log"
test "$(nvidia-smi --query-gpu=name,compute_cap --format=csv,noheader)" = 'NVIDIA GeForce RTX 4090, 8.9'
nvidia-smi --query-gpu=name,uuid,compute_cap,driver_version --format=csv > "$out/device.csv"
sha=$(awk '$2 == "paired.cubin" { print $1 }' device.sha256)
[[ "$sha" =~ ^[0-9a-f]{64}$ ]]
./paired-checker finite-export base.uorbfy03 paired.cubin "$sha" "$out/checkpoints" > "$out/finite.json"
(
    cd "$out/checkpoints"
    sha256sum --strict -c - <<'CHECKPOINTS'
1cfd72048fab4a613d575bd5bb1eeb8be4bf1318ef37c2edfd2bb23534e4f1e8  zero.uorbfy03
03668ee3c50df38ff1875069e861e386753580dbdf80865ce719f7da748f259c  active.uorbfy03
CHECKPOINTS
) > "$out/checkpoint-verify.log"
./paired-checker verify-export base.uorbfy03 "$out/checkpoints" > "$out/readback.json"
test -s "$out/finite.json" && test -s "$out/readback.json"
