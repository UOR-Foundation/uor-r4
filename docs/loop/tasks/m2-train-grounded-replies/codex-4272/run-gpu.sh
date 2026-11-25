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
timed() {
    local receipt=$1 start end
    shift
    start=$(date +%s%N)
    "$@"
    end=$(date +%s%N)
    printf 'elapsed_ns=%s\n' "$((end-start))" > "$receipt"
}
mkdir -p "$output/finite/fit/"{joint,independent}
./joint-readback fixture "$output/finite/input"
./joint-device fit "$output/finite/input/pair.bin" "$output/finite/input/ending.bin" "$output/finite/input/pairs.tsv" "$output/finite/fit"
./joint-readback verify "$output/finite/input/pair.bin" "$output/finite/input/ending.bin" "$output/finite/input/pairs.tsv" "$output/finite/fit"
./joint-readback check-fixture "$output/finite/fit"
if [[ $mode == all ]]; then
    sha256sum --strict --quiet -c train.sha256
    timed "$output/frames.time" ./window-bridge frames parent.d11 prior-joint.d11 tokenizer.json route-map.json teacher.jsonl "$input/teacher-device" "$output/frames"
    # The Rust trim verifies every matched ordinal and the intact device packet bounds before fitting.
    ./panel-builder trim-frames "$input" "$output/frames" "$output/matched"
    mkdir -p "$output/fit/"{joint,independent}
    timed "$output/fit.time" ./joint-device fit "$output/matched/pair.bin" "$output/matched/ending.bin" pairs.tsv "$output/fit"
    ./joint-readback verify "$output/matched/pair.bin" "$output/matched/ending.bin" pairs.tsv "$output/fit"
fi
date -u +%FT%T.%NZ > "$output/complete.utc"
