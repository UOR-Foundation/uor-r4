#!/usr/bin/env bash
# The same sealed inputs and command run under an exclusive RTX 4090 lease.
set -euo pipefail
input=$(realpath "${1:?sealed inputs}")
output=$(realpath -m "${2:?new result directory}")
mode=${3:-all}
[[ $mode == all || $mode == finite ]]
mkdir "$output"
exec > >(tee "$output/run.log") 2>&1
export CUDA_DISABLE_PTX_JIT=1
nvidia-smi -i 0 --query-gpu=name,compute_cap,uuid,driver_version --format=csv,noheader > "$output/device.csv"
grep -q '^NVIDIA GeForce RTX 4090, 8\.9, GPU-' "$output/device.csv"
cd "$input"
sha256sum --strict --quiet -c files.sha256
date -u +%FT%T.%NZ > "$output/start.utc"
mkdir -p "$output/finite/fit/"{joint,independent}
./joint-readback fixture "$output/finite/input"
./joint-device fit "$output/finite/input/pair.bin" "$output/finite/input/ending.bin" "$output/finite/input/pairs.tsv" "$output/finite/fit"
./joint-readback verify "$output/finite/input/pair.bin" "$output/finite/input/ending.bin" "$output/finite/input/pairs.tsv" "$output/finite/fit"
./joint-readback check-fixture "$output/finite/fit"
if [[ $mode == all ]]; then
    sha256sum --strict --quiet -c train.sha256
    /usr/bin/time -f 'elapsed_s=%e peak_host_rss_kib=%M' -o "$output/frames.time" ./window-bridge frames parent.d11 prior-joint.d11 tokenizer.json route-map.json teacher.jsonl "$input/teacher-device" "$output/frames"
    jq -e --slurpfile rows "$output/frames/order.json" '(.families|length)==8 and .rows==($rows[0]|length)' "$output/frames/frames.json" > /dev/null
    # The pair endpoints use teacher ordinals. Unmatched census controls have no placement.
    jq -r '.[]|.id' "$output/frames/order.json" > "$output/frame-ids.txt"
    jq -r '.id' teacher.jsonl | cmp - "$output/frame-ids.txt"
    jq -r 'to_entries[]|[.key,.value.family,.value.id]|@tsv' "$output/frames/order.json" > "$output/frame-index.tsv"
    awk -F '\t' 'NR==FNR {seen[$1]=$2 FS $3; next} !($1 in seen) || seen[$1]!=$2 FS $4 {exit 1}' "$output/frame-index.tsv" rows.tsv
    mkdir -p "$output/fit/"{joint,independent}
    /usr/bin/time -f 'elapsed_s=%e peak_host_rss_kib=%M' -o "$output/fit.time" ./joint-device fit "$output/frames/pair.bin" "$output/frames/ending.bin" pairs.tsv "$output/fit"
    ./joint-readback verify "$output/frames/pair.bin" "$output/frames/ending.bin" pairs.tsv "$output/fit"
fi
date -u +%FT%T.%NZ > "$output/complete.utc"
