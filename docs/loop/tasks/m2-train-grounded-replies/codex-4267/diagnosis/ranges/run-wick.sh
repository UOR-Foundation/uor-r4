#!/usr/bin/env bash
set -euo pipefail
recipe=$(cd "$(dirname "$0")" && pwd)
root=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase
out="$root/${1:?new diagnosis-ranges-* directory}"
case "$out" in "$root"/diagnosis-ranges-*) ;; *) exit 2 ;; esac
test "$(dirname "$out")" = "$root"
test "$(hostname -s)" = wick
fit="$root/fit-v2"
train="$root/panel/train-v1/train/teacher.jsonl"
paired="$root/diagnosis-fit-v2/fold-pairs.json"
source="$root/diagnosis-source-v1/source-ambiguity.json"
mkdir "$out"
test "$(findmnt -no FSTYPE --target "$out")" = zfs
(cd "$recipe" && sha256sum --strict --quiet -c build.sha256)
printf '%s  %s\n' \
    ab81d6f0f01cea876db022fc1dcecbc37edd06e5e7bc57f4ea41af47d7d1c5c1 "$train" \
    a07308654808e2f591f81022f7313c8bd0ac559464b2da6f81e0b1832a529e60 "$paired" \
    eeb093d20c184fd0512416481152520cd5c4272757347e2293b1e2615243cea8 "$source" \
    bb39ecbd3934f4ee8640a82b877020555c6eb2c06290dd0591e87079fcc6d29e "$fit/fit/projection.words" \
    408add20c1d08cd43ddaf5e2057530b89c8acf8bec98c32530a9c2615ea5d81e "$fit/fit/device.words" \
    2c247614040dd70e4a4951bd192e9c67956cb4310ff77c54bdb8d55752826365 "$fit/lofo.json" \
    > "$out/expected.sha256"
sha256sum --strict --quiet -c "$out/expected.sha256"
jq -er -n --slurpfile train "$train" --slurpfile diagnosis "$paired" --slurpfile source "$source" \
    -f "$recipe/tasks.jq" > "$out/tasks.tsv"
sha256sum "$train" "$paired" "$source" "$fit/fit/"{projection,device}.words "$out/tasks.tsv" \
    "$recipe/build.sha256" "$recipe/reduce" > "$out/inputs.sha256"
(
    lock="$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
    test -f "$lock"
    exec 9>>"$lock"
    flock -n 9
    nvidia-smi --query-gpu=index,name,uuid,driver_version,memory.free --format=csv,noheader > "$out/device.txt"
    nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader > "$out/other-jobs.txt"
    test ! -s "$out/other-jobs.txt"
    test "$(nvidia-smi --query-gpu=memory.free --format=csv,noheader,nounits --id=0)" -ge 4096
    export CUDA_VISIBLE_DEVICES=0
    export LD_LIBRARY_PATH="/usr/local/cuda/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    date -u +%FT%T.%NZ > "$out/started-at.txt"
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$out/resources.txt" \
      "$recipe/reduce" "$out/tasks.tsv" "$fit/fit/projection.words" "$fit/fit/device.words" \
      > "$out/reduction.tsv" 2> "$out/reduction.stderr"
    date -u +%FT%T.%NZ > "$out/finished-at.txt"
)
jq -enR -f "$recipe/summarize.jq" "$out/reduction.tsv" > "$out/summary.json"
jq -en --slurpfile old "$fit/lofo.json" --slurpfile new "$out/summary.json" '
    $old[0].phased as $old | $new[0] as $new |
    all([["role","opening","role_pairs"],["release","remaining","horizon_pairs"]][];
        . as [$axis,$numbers,$pairs] |
        ($new[$axis].issued.all.rows.correct // 0) == $old[$numbers].total.correct and
        ($new[$axis].issued.all.rows.missing // 0) == $old[$numbers].total.missing and
        ($new[$axis].issued.all.patterns["both-correct"] // 0) == $old[$pairs].both_strict)' \
    > "$out/original-match.json"
(cd "$out" && sha256sum expected.sha256 inputs.sha256 device.txt other-jobs.txt started-at.txt finished-at.txt resources.txt \
    reduction.tsv reduction.stderr summary.json original-match.json > SHA256SUMS)
cat "$out/SHA256SUMS"
