#!/usr/bin/env bash
set -euo pipefail
umask 077
w=$(realpath "${1:?coordinator root}")
out=${2:?fresh fit root}
fitpin=${3:?TRAIN TSV pin}
swapin=${4:?exchanged TRAIN TSV pin}
r=/mnt/plexpool/uor-r4-corpus/runs
[[ "$(hostname -s)" == wick && "$out" == "$r/"* ]]
test -s "$w/device/COMPLETE"
(cd "$w/device" && sha256sum --strict --status -c members.sha256)
inputs="$w/natural-features"
(cd "$inputs" && sha256sum --strict --status -c members.sha256)
mkdir "$out"; cd "$out"
bin="$HOME/uor-r4/local/codex/release-head-4376/release-head-cuda"
f="$HOME/uor-r4/local/codex/release-head-4376/fixture-v1"
model=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum -c --strict - >> pins.log; }
check 8ae0568852ab451ad41ca4db77e7316fafe607f42c4b45922703daacddafe5d9 "$bin"
check "$fitpin" "$inputs/fit.tsv"; check "$swapin" "$inputs/exchanged.tsv"
awk 'NF!=514 || ($2!=0 && $2!=1){exit 1} {n[$2]++} END{if(n[0]!=24 || n[1]!=24)exit 1}' "$inputs/fit.tsv"
awk 'NR==FNR{label[$1]=$2;next} !($1 in label)||$2!=1-label[$1]{exit 1}' "$inputs/fit.tsv" "$inputs/exchanged.tsv"
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || exit 75
nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
test "$(wc -l <device.csv)" -eq 1; grep -q 'RTX 4090.*8.9' device.csv
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
hash(){ sha256sum "$1"|cut -d' ' -f1; }
"$bin" fit "$model" "$(hash "$f/train.tsv")" "$f/train.tsv" finite.bin
cmp finite.bin "$f/head.bin"
"$bin" score "$model" "$(hash "$f/eval.tsv")" finite.bin "$f/eval.tsv" finite.tsv
cmp finite.tsv "$f/expected.tsv"
date -u +%FT%TZ > start
for arm in aligned exchanged; do
    input=fit; pin=$fitpin; if [[ $arm == exchanged ]]; then input=exchanged; pin=$swapin; fi
    /usr/bin/time -f '%e' -o "$arm.fit-seconds" "$bin" fit "$model" "$pin" "$inputs/$input.tsv" "$arm.bin"
    test "$(wc -c <"$arm.bin")" -eq 4188
done
sha256sum aligned.bin exchanged.bin > frozen-heads.sha256
for panel in natural explicit previous; do
    case "$panel" in natural) features=$inputs;; explicit) features="$w/prior4374";; previous) features="$w/prior4375";; esac
    (cd "$features" && sha256sum --strict --status -c members.sha256)
    for arm in aligned exchanged; do
        sha256sum --strict --status -c frozen-heads.sha256
        "$bin" score "$model" "$(hash "$features/score.tsv")" "$arm.bin" "$features/score.tsv" "$arm-$panel.tsv"
    done
done
date -u +%FT%TZ > end
sha256sum *.bin *.tsv *.log *.csv *.fit-seconds start end frozen-heads.sha256 > members.sha256
sha256sum --strict --status -c members.sha256
date -u +%FT%TZ > COMPLETE
