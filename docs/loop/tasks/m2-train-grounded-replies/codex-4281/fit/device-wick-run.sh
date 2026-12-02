#!/usr/bin/env bash
set -euo pipefail
mode=${1:?finite or fit}
device=$(realpath "${2:?sealed AOT fitter}")
test "$(hostname -s)" = wick
export CUDA_DISABLE_PTX_JIT=1
export CUDA_FORCE_PTX_JIT=0

fit_once() {
    local baseline=$1 packet=$2 run=$3
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$run.time" \
        "$device" fit "$baseline" "$packet" "$run.words" > "$run.jsonl"
}

case "$mode" in
    finite)
        rank=$(realpath "${3:?unchanged AOT rank reader}")
        fixture=$(realpath "${4:?finite oracle executable}")
        out=$(realpath -m "${5:?new finite output directory}")
        "$fixture" create "$out"
        fit_once "$out/baseline.words" "$out/train.bin" "$out/fit"
        fit_once "$out/baseline.words" "$out/train.bin" "$out/repeat"
        cmp "$out/fit.jsonl" "$out/repeat.jsonl"
        jq -e -s '
            length == 9 and all(.[];
                .pairs == (if .fold == 8 then 16 else 14 end) and
                .unique_pair_signatures == 2 and
                .changed_slots == [0,0,1] and .changed_coordinates == [0,0,1] and
                .before == {both_strict:0, strict_sides:0, clipped_margin:(-8 * .pairs), tied_sides:.pairs} and
                .after == {both_strict:(.pairs / 2), strict_sides:.pairs, clipped_margin:(8 * .pairs), tied_sides:.pairs}
            )
        ' "$out/fit.jsonl"
        "$rank" rank "$out/baseline.words" "$out/queries.bin" "$out/baseline-rank.words"
        "$rank" rank "$out/fit.words" "$out/queries.bin" "$out/fit-rank.words"
        if "$device" fit "$out/baseline.words" "$out/malformed.bin" "$out/malformed.words" > "$out/malformed.log" 2>&1; then
            echo 'Duplicate address tuple incorrectly accepted' >&2
            exit 1
        fi
        "$fixture" verify "$out"
        (cd "$out" && sha256sum -- *.bin *.words *.jsonl *.time *.log > SHA256SUMS)
        ;;
    fit)
        baseline=$(realpath "${3:?unchanged fitted baseline}")
        packet=$(realpath "${4:?sealed TRAIN pair packet}")
        out=$(realpath -m "${5:?new fit output directory}")
        mkdir "$out"
        fit_once "$baseline" "$packet" "$out/primary"
        fit_once "$baseline" "$packet" "$out/repeat"
        cmp "$out/primary.words" "$out/repeat.words"
        cmp "$out/primary.jsonl" "$out/repeat.jsonl"
        (cd "$out" && sha256sum -- *.words *.jsonl *.time > GPU-FIT.sha256)
        ;;
    *) exit 64 ;;
esac
