#!/usr/bin/env bash
set -euo pipefail

# Run from the staged learn directory while the caller holds the Wick GPU lease.
sha256sum -c preflight/sha256sums.txt
mkdir results
driver=source/target/release/codex-4400-learn
fit_control=source/controls/geometry.txt
blind_control=source/controls/blind-geometry.txt
nvidia-smi --query-gpu=name,index,uuid,driver_version --format=csv > results/device.csv

bin/learner-gpu fit "$fit_control" 0 > results/finite-grid-gpu.txt
bin/learner-host fit "$fit_control" 0 > results/finite-grid-host.txt
cmp results/finite-grid-gpu.txt results/finite-grid-host.txt
"$driver" seal results/finite-grid-gpu.txt results/finite-models
for arm in correct exchanged no-update; do
    offset=$("$driver" offset "results/finite-models/$arm.bin")
    bin/learner-gpu score "$blind_control" "$offset" > "results/finite-$arm-gpu.txt"
    bin/learner-host score "$blind_control" "$offset" > "results/finite-$arm-host.txt"
    cmp "results/finite-$arm-gpu.txt" "results/finite-$arm-host.txt"
done
# Independently enumerated signed L1 scores in the three planted records.
printf '%s\n' -5 -1 -4 -5 -1 -3 -7 -1 -4 -8 | cmp - results/finite-correct-gpu.txt
printf '%s\n' 0 -6 -9 0 -6 -8 -2 -6 -9 -13 | cmp - results/finite-exchanged-gpu.txt
printf '%s\n' -3 -3 -6 -3 -3 -5 -5 -3 -6 -10 | cmp - results/finite-no-update-gpu.txt
jq -se 'map([.offset, .wins]) == [[2,3],[-3,2],[0,1]]' results/finite-models/fit.jsonl > /dev/null
printf '%s\n' 'row 3' 'row 3' 'row 3' | cmp - <(tail -3 results/finite-grid-gpu.txt)
printf '%s\n' 'finite grid, oracle flags and score vectors match' > results/finite-parity.txt

bin/learner-gpu fit preflight/train.packet 0 > results/train-grid-gpu.txt
"$driver" seal results/train-grid-gpu.txt results/models
for arm in correct exchanged no-update; do
    offset=$("$driver" offset "results/models/$arm.bin")
    bin/learner-gpu score preflight/blind.packet "$offset" > "results/scores-$arm-gpu.txt"
    "$driver" emit ../panel/blind.jsonl "results/scores-$arm-gpu.txt" "results/select-$arm.jsonl"
done
sha256sum results/device.csv results/train-grid-gpu.txt results/scores-*-gpu.txt \
    results/models/* results/select-*.jsonl > results/measured.sha256

bin/learner-host fit preflight/train.packet 0 > results/train-grid-host.txt
cmp results/train-grid-gpu.txt results/train-grid-host.txt
for arm in correct exchanged no-update; do
    offset=$("$driver" offset "results/models/$arm.bin")
    bin/learner-host score preflight/blind.packet "$offset" > "results/scores-$arm-host.txt"
    cmp "results/scores-$arm-gpu.txt" "results/scores-$arm-host.txt"
done
printf '%s\n' 'TRAIN grid, oracle flags and all blind integer score vectors match' > results/measured-parity.txt
find results -type f ! -name sha256sums.txt -print0 | sort -z | xargs -0 sha256sum > results/sha256sums.txt
