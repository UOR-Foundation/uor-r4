#!/usr/bin/env bash
# Use a fresh private capture directory on the Wick ZFS dataset.
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
script=$(realpath -- "$0")

cases=$(realpath -- "${1:?prepared cases}")
cases_pin=${2:?frozen case manifest hash}
grader=$(realpath -- "${3:?built grader}")
output=$(realpath -m -- "${4:?fresh capture directory}")
runs=/mnt/plexpool/uor-r4-corpus/runs
carry="$runs/20261128-codex-compact-human-carry"
weights="$runs/20261128-codex-matched-human-weights"
chat="$runs/20261128-codex-4372-client.HxSuUI0t/target/release/uor-chat"
tokenizer="$runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
runner="$carry/run/device-v2"
cubin="$carry/run/probe-final.sm89.cubin"
parent="$carry/assets/model.uorbfy03"
fixture="$carry/assets/historical.json"
test "$(hostname -s)" = wick
[[ "$output" == "$runs/"* ]]
mkdir -- "$output"
cd -- "$output"
check() { printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c - >> inputs.log; }
check "$cases_pin" "$cases/members.sha256"
(cd -- "$cases" && sha256sum --strict -c members.sha256) > cases-check.log
check 060656123fbbf80d9498db30d9ee2d799eb3a642768836b0e1b2d1ed5804c6d9 "$runner"
check 8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713 "$cubin"
check 20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589 "$parent"
check dcc3019546fd1fe6e272aa71a64d694db2754b946bc82638f64b19671e47d04d "$fixture"
check ae4d775a2f8ca25a1b71ae86cbd9fd1f778dcb206622e34f826289f078c05835 "$chat"
check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer"
sha256sum "$grader" "$script" > tooling.sha256
jq -s -e 'length == 16 and map(.id) == [range(1;17)]' "$cases/cases.jsonl" >/dev/null
jq -r '[.id,.pair,.condition,.claim_pin] | @tsv' "$cases/cases.jsonl" > schedule.tsv
"$grader" --references "$tokenizer" "$cases/cases.jsonl" > references.json

exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || { echo 'Wick GPU lease occupied' >&2; exit 75; }
nvidia-smi --query-gpu=name,uuid,compute_cap,memory.used,memory.free --format=csv,noheader > device.csv
grep -q 'RTX 4090.*8.9' device.csv
test "$(wc -l < device.csv)" -eq 1
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
"$runner" --finite "$cubin" > finite.json
jq -e '.finite=="PASS" and .gpu_cc==[8,9] and .finite_transitions_checked==27 and .label_independence' finite.json >/dev/null
"$runner" --historical "$cubin" "$parent" "$fixture" > historical.json
jq -e '.historical=="PASS" and .greedy_ids_checked==128 and .q48_masses_checked==128 and .batched_greedy_ids_checked==128' historical.json >/dev/null
for endpoint in zero paired; do
    case "$endpoint" in
        zero)
            manifest_pin=275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f
            model_pin=16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add
            ;;
        paired)
            manifest_pin=b52d9fe331324f2c1d2acc97fe28d1da4fd4e4d7d789ce2feb39a840e5bfbdeb
            model_pin=1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e
            ;;
    esac
    manifest="$weights/$endpoint/cold/manifest.json"
    model="$weights/$endpoint/progress/0089/train/steps/0089/model.uorbfy03"
    device_model="$weights/$endpoint/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03"
    check "$manifest_pin" "$manifest"
    check "$model_pin" "$model"
    check "$model_pin" "$device_model"
    mkdir -- "$endpoint"
    date -u +%FT%TZ > "$endpoint/start"
    args=("$cubin" "$device_model" "$cases/pairs.jsonl" 1 1)
    printf '%s\0' "$runner" "${args[@]}" > "$endpoint/cuda-argv.nul"
    "$runner" "${args[@]}" > "$endpoint/cuda.jsonl" 2> "$endpoint/cuda-device.json"
    jq -e --arg model "$model_pin" '
        .artifact_sha256==$model and .gpu_cc==[8,9] and .cap==1 and .eos==[1,1]
        and .cubin_sha256=="8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713"
    ' "$endpoint/cuda-device.json" >/dev/null
    jq -s -e 'length == 8 and map(.pair_id) == [range(1;9)]' "$endpoint/cuda.jsonl" >/dev/null
    while IFS=$'\t' read -r id pair condition pin; do
        printf -v row '%04d' "$id"
        src="$cases/$row"
        out="$output/$endpoint/$row"
        mkdir -- "$out"
        args=(--butterfly-v3 "$manifest" "$manifest_pin" "$model"
            "$tokenizer" "$src/messages.json" 48 --trace "$out/trace.json"
            --source-action "$src/true.json" "$pin")
        printf '%s\0' "$chat" "${args[@]}" > "$out/argv.nul"
        status=0
        "$chat" "${args[@]}" > "$out/response.bytes" 2> "$out/stderr" || status=$?
        printf '%s\n' "$status" > "$out/status"
        "$grader" "$tokenizer" "$cases/cases.jsonl" "$output/$endpoint" "$id" > "$out/grade.json"
    done < schedule.tsv
    date -u +%FT%TZ > "$endpoint/end"
    jq -s --arg endpoint "$endpoint" -f "$here/summary.jq" "$endpoint"/????/grade.json > "$endpoint/summary.json"
done
find . -type f ! -name members.sha256 ! -name verified.txt ! -name COMPLETE -print0 | sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict -c members.sha256 > verified.txt
date -u +%FT%TZ > COMPLETE
