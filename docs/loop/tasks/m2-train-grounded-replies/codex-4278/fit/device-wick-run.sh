#!/usr/bin/env bash
set -euo pipefail
mode=${1:?finite, fit or rank}
device=$(realpath "${2:?sealed AOT executable}")
export CUDA_DISABLE_PTX_JIT=1
export CUDA_FORCE_PTX_JIT=0
test "$(hostname -s)" = wick
case "$mode" in
    finite)
        tool=$(realpath "${3:?Rust readback}")
        fixture=$(realpath "${4:?prepared fixture}")
        "$device" fit "$fixture/fixture.bin" "$fixture/fixture-fit.words"
        "$tool" fixture-check "$fixture" "$fixture/fixture-fit.words"
        "$device" rank "$fixture/fixture-fit.words" "$fixture/fixture-queries.bin" "$fixture/fixture-actual.words"
        cmp "$fixture/fixture-oracle.words" "$fixture/fixture-actual.words"
        (cd "$fixture" && sha256sum -- *.bin *.words > SHA256SUMS)
        ;;
    fit)
        observations=$(realpath "${3:?TRAIN-only observations}")
        out=$(realpath -m "${4:?new output directory}")
        mkdir "$out"
        for attempt in primary repeat; do
            start=$(date +%s%N)
            "$device" fit "$observations" "$out/$attempt.words"
            end=$(date +%s%N)
            printf 'elapsed_ns=%s\n' "$((end-start))" > "$out/$attempt.time"
        done
        cmp "$out/primary.words" "$out/repeat.words"
        (cd "$out" && sha256sum -- *.words *.time > GPU-FIT.sha256)
        ;;
    rank)
        fit=$(realpath "${3:?verified GPU fit}")
        root=$(realpath "${4:?prepared readback root}")
        for cohort in dev natural; do
            "$device" rank "$fit" "$root/$cohort/queries.bin" "$root/$cohort/device.words"
            cmp "$root/$cohort/rust.words" "$root/$cohort/device.words"
            (cd "$root/$cohort" && sha256sum -- queries.bin *.words rust.json rust.jsonl > READBACK.sha256)
        done
        ;;
    *) exit 64 ;;
esac
