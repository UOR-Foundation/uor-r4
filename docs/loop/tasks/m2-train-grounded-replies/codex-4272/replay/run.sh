#!/usr/bin/env bash
# Wrapped GPU job, usable on the lease or by Wick's separately locked worker.
set -euo pipefail
export CUDA_DISABLE_PTX_JIT=1
bundle=$(realpath "${1:?sealed input path}")
out=$(realpath -m "${2:?new result directory}")
driver=${3:?expected NVIDIA driver}
mode=${4:-full}
[[ $mode == finite || $mode == full ]]
mkdir -m 700 "$out"
date -u +%FT%TZ > "$out/started.utc"
cd "$bundle"
test "$(uname -m)" = x86_64
getconf GNU_LIBC_VERSION > "$out/libc.txt"
nvidia-smi -i 0 --query-gpu=name,compute_cap,uuid,driver_version,memory.free --format=csv,noheader > "$out/gpu.csv"
awk -F ', *' -v driver="$driver" '$1=="NVIDIA GeForce RTX 4090" && $2=="8.9" && $4==driver {ok=1} END {exit !ok}' "$out/gpu.csv"
printf '%s  %s\n' ebfcc40ff6b1bc3d50538853e7ebde2024b3c33c7358c0915b933c95ce286c62 window-device-int | sha256sum --strict -c -
./window-device-int finite | tee "$out/finite.log"
if [[ $mode == full ]]; then
    sha256sum --strict --quiet -c input.sha256
    test "$(wc -l <cohorts.tsv)" -eq 18
    work=$(mktemp -d "$out/.models.XXXXXX")
    trap 'rm -f -- "$work/current.d11"; rmdir -- "$work"' EXIT
    while IFS=$'\t' read -r cohort artifact capture expected prefix_bytes model_bytes; do
        [[ $cohort =~ ^(independent|joint)-fold-[0-8]$ && $expected =~ ^(16|64)$ ]]
        test "$(stat -c %s "$cohort.prefix")" = "$prefix_bytes"
        cat "$cohort.prefix" parent.d11 > "$work/current.d11"
        test "$(stat -c %s "$work/current.d11")" = "$model_bytes"
        printf '%s  %s\n' "$artifact" "$work/current.d11" "$capture" "$cohort.jsonl" | sha256sum --strict --quiet -c -
        started=$(date +%s%N)
        ./window-bridge verify "$work/current.d11" tokenizer.json "$cohort.jsonl" "$bundle/window-device-int" "$out/$cohort"
        printf '%s\t%s\n' "$cohort" "$(( $(date +%s%N) - started ))" >> "$out/cohort-wall-ns.tsv"
        test -s "$out/$cohort/verify.json" && test -s "$out/$cohort/slot-parity.json"
    done < cohorts.tsv
    test "$(wc -l <"$out/cohort-wall-ns.tsv")" -eq 18
fi
date -u +%FT%TZ > "$out/completed.utc"
