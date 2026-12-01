#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
cases=$(realpath "${1:?frozen cases}")
pin=${2:?trusted cases manifest hash}
out=${3:?fresh capture root}
[[ "$(hostname -s)" == wick && "$out" == "$r/"* ]]
mkdir "$out"; cd "$out"
carry="$r/20261128-codex-compact-human-carry"
runner="$carry/run/device-v2"; cubin="$carry/run/probe-final.sm89.cubin"
model="$r/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
modelpin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum -c --strict - >> pins.log; }
check "$pin" "$cases/members.sha256"
(cd "$cases" && sha256sum -c --strict --status members.sha256)
check "$modelpin" "$model"
check 060656123fbbf80d9498db30d9ee2d799eb3a642768836b0e1b2d1ed5804c6d9 "$runner"
check 8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713 "$cubin"
check 20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589 "$carry/assets/model.uorbfy03"
check dcc3019546fd1fe6e272aa71a64d694db2754b946bc82638f64b19671e47d04d "$carry/assets/historical.json"
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || exit 75
nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
test "$(wc -l < device.csv)" -eq 1; grep -q 'RTX 4090.*8.9' device.csv
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
"$runner" --finite "$cubin" > finite.json
jq -e '.finite=="PASS" and .finite_transitions_checked==27 and .label_independence' finite.json >/dev/null
"$runner" --historical "$cubin" "$carry/assets/model.uorbfy03" "$carry/assets/historical.json" > historical.json
jq -e '.historical=="PASS" and .greedy_ids_checked==128 and .batched_greedy_ids_checked==128' historical.json >/dev/null
date -u +%FT%TZ > start
"$runner" "$cubin" "$model" "$cases/pairs.jsonl" 1 1 > cuda.jsonl 2> device.json
jq -e --arg pin "$modelpin" '.artifact_sha256==$pin and .gpu_cc==[8,9] and .cap==1 and .eos==[1,1]' device.json >/dev/null
test "$(wc -l <cuda.jsonl)" -eq "$(wc -l <"$cases/pairs.jsonl")"
date -u +%FT%TZ > end
sha256sum cuda.jsonl *.json *.log *.csv start end > members.sha256
sha256sum -c --strict --status members.sha256
date -u +%FT%TZ > COMPLETE
