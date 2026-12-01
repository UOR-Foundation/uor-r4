#!/usr/bin/env bash
set -euo pipefail
umask 077
runs=/mnt/plexpool/uor-r4-corpus/runs
out=${1:?fresh fit capture}
baseline=${2:?sealed baseline capture}
route=${3:?verified baseline route receipt}
route_pin=${4:?trusted route receipt hash}
[[ "$(hostname -s)" == wick && "$out" == "$runs/"* ]]
test -s "$baseline/COMPLETE"
(cd "$baseline" && sha256sum --strict -c --status members.sha256)
printf '%s  %s\n' "$route_pin" "$route" | sha256sum --strict --status -c -
jq -e '[.rows[]|select(.split=="reserved_from_public_train")]|group_by(.pair)|length==3 and any(.[];any(.[];.release_correct==false))' "$baseline/natural/grade.json" >/dev/null
mkdir "$out"
cd "$out"
parent="$runs/20261128-codex-matched-human-weights/zero/received/verified/matched-human-weights/train/steps/0089"
fit="$runs/20261128-codex-4375-census.4cNcNWJR/native-train.jsonl"
binary="$runs/20261128-codex-4375-release-finite.xNIyn2aV/docs/loop/tasks/end-to-end-integration/codex-4375/trainer/target/release/release-mask-finite"
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c - >> inputs.log; }
check dc12168384691fe5104adead51381d842e1e5b143eb1e3dc765a0f4a1b4d8c19 "$binary"
check 16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add "$parent/model.uorbfy03"
check 8b5f9d72b33a8760e37bc8853018a56502def0ec500ed38877c9d2385b19a24b "$parent/adam-m.i32le"
check 3c775b924badf035d034696b7f8e7c8e3b4256f2accabea9cc4c9df883763ecd "$parent/adam-v.u64le"
check fdeafdb91b2128f3679bcdb604ce12261c64b0be7d6b3dd5b2137cc90b2ba50a "$parent/receipt.json"
trainpin=57b9cd92403fe1387a46b42bde5309c9447d5d69a4cdaa857aaf62c5a2747415
check "$trainpin" "$fit"
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || exit 75
nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
test "$(wc -l <device.csv)" -eq 1
grep -q 'RTX 4090.*8.9' device.csv
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
for arm in aligned exchanged; do
    date -u +%FT%TZ > "$arm.start"
    "$binary" --paired-fit "$arm" "$fit" "$trainpin" "$parent" "$out/$arm" > "$arm.stdout" 2>"$arm.stderr"
    date -u +%FT%TZ > "$arm.end"
    jq -se 'length==3 and map(.optimizer_step)==[3423,3424,3425] and all(.[]; .supervised==2)' "$arm"/step-*.json >/dev/null
done
find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
date -u +%FT%TZ > COMPLETE
