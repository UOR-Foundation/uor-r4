#!/usr/bin/env bash
# Counterfactual read from an identical bag of ordered original token IDs.
set -euo pipefail
umask 077
[[ $# == 4 ]]
emit=$(realpath "$1")
read_gpu=$(realpath "$2")
table=$(realpath "$3")
out=$4
mkdir "$out"
cd "$out"
for side in stop continue; do
    a=401; b=402
    if [[ $side == continue ]]; then a=402; b=401; fi
    printf '1\t%d\t0\n0\t%d\t0\n' "$a" "$b" >> train.tsv
    for ((i=0;i<62;i++)); do printf '0\t300\t0\n'; done >> train.tsv
    if [[ $side == continue ]]; then printf '0\t701\t1\n' >> train.tsv; fi
    printf '0\t1\t1\n' >> train.tsv
    {
        printf '%d,%d' "$a" "$b"
        for ((i=0;i<62;i++)); do printf ',300'; done
    } > "$side.prompt"
done
for side in stop continue; do tr ',' '\n' < "$side.prompt" | sort -n > "$side.bag"; done
cmp stop.bag continue.bag
! cmp -s stop.prompt continue.prompt || exit 1
"$emit" train.tsv physical.tsv 2> emit-device.txt
"$table" pack train.tsv physical.tsv 100000 full.bin
"$table" pack train.tsv physical.tsv 90 unigram.bin
printf '0\t64\t1\t1\nstop\teos\n' > full-stop.expected
printf '0\t64\t701\t1\n1\t64\t1\t1\nstop\teos\n' > full-continue.expected
printf '0\t0\t1\t2\nstop\teos\n' > unigram-stop.expected
cp unigram-stop.expected unigram-continue.expected
for arm in full unigram; do
    for side in stop continue; do
        prompt=$(cat "$side.prompt")
        "$table" read "$arm.bin" 4 1 "$prompt" > "$arm-$side.cold"
        "$read_gpu" "$arm.bin" 4 1 "$prompt" > "$arm-$side.cuda" 2> "$arm-$side.device"
        cmp "$arm-$side.expected" "$arm-$side.cold"
        cmp "$arm-$side.expected" "$arm-$side.cuda"
    done
done
wc -c full.bin unigram.bin
