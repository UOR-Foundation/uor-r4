#!/usr/bin/env bash
set -euo pipefail
umask 077
model=$(realpath "${1:?endpoint model}")
pin=${2:?trusted checkpoint SHA256}
out=${3:?new capture root}
grader=$(realpath "${4:?sealed grader}")
gradepin=${5:?trusted grader SHA256}
runs=/mnt/plexpool/uor-r4-corpus/runs
[[ "$(hostname -s)" == wick && "$out" == "$runs/"* ]]
mkdir "$out"
cd "$out"
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c - >> intake.log; }
chat="$runs/20261128-codex-4372-client.HxSuUI0t/target/release/uor-chat"
tok="$runs/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
carry="$runs/20261128-codex-compact-human-carry"
runner="$carry/run/device-v2"
cubin="$carry/run/probe-final.sm89.cubin"
oldmanifest="$runs/20261128-codex-matched-human-weights/zero/cold/manifest.json"
check "$pin" "$model"
check "$gradepin" "$grader"
check ae4d775a2f8ca25a1b71ae86cbd9fd1f778dcb206622e34f826289f078c05835 "$chat"
check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tok"
check 275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f "$oldmanifest"
check 060656123fbbf80d9498db30d9ee2d799eb3a642768836b0e1b2d1ed5804c6d9 "$runner"
check 8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713 "$cubin"
check 20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589 "$carry/assets/model.uorbfy03"
check dcc3019546fd1fe6e272aa71a64d694db2754b946bc82638f64b19671e47d04d "$carry/assets/historical.json"
jq -cj --arg pin "$pin" '.checkpoint_sha256=$pin' "$oldmanifest" > manifest.json
manifest=$(realpath manifest.json)
mpin=$(sha256sum "$manifest" | cut -d' ' -f1)
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || exit 75
nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader > device.csv
test "$(wc -l <device.csv)" -eq 1
grep -q 'RTX 4090.*8.9' device.csv
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES=0
"$runner" --finite "$cubin" > finite.json
jq -e '.finite=="PASS" and .finite_transitions_checked==27 and .label_independence' finite.json >/dev/null
"$runner" --historical "$cubin" "$carry/assets/model.uorbfy03" "$carry/assets/historical.json" > historical.json
jq -e '.historical=="PASS" and .greedy_ids_checked==128 and .batched_greedy_ids_checked==128' historical.json >/dev/null
for panel in natural regression; do
    if [[ $panel == natural ]]; then
        cases="$runs/20261128-codex-4375-census.4cNcNWJR/cases"
        check f1a154477a36a093e185ef5a46353f400e1a4769a97feb07a548fbaa8a78396f "$cases/members.sha256"
    else
        cases="$runs/20261128-codex-4374-panel.MYIRjSH0/cases"
        check b1ab9897266b001b1c0b4cb558069f10031ca681da000c90171e77ff345bf041 "$cases/members.sha256"
    fi
    mkdir "$panel"
    (cd "$cases" && sha256sum --strict --status -c members.sha256)
    date -u +%FT%TZ > "$panel/start"
    "$runner" "$cubin" "$model" "$cases/pairs.jsonl" 1 1 > "$panel/cuda.jsonl" 2> "$panel/device.json"
    jq -e --arg pin "$pin" '.artifact_sha256==$pin and .gpu_cc==[8,9] and .cap==1 and .eos==[1,1]' "$panel/device.json" >/dev/null
    while read -r row; do
        id=$(jq -er '.id' <<<"$row")
        auth=$(jq -er '.claim_pin' <<<"$row")
        printf -v num '%04d' "$id"
        src="$cases/$num"
        dest="$panel/$num"
        mkdir "$dest"
        args=(--butterfly-v3 "$manifest" "$mpin" "$model" "$tok" "$src/messages.json" 128 --trace "$dest/trace.json" --source-action "$src/true.json" "$auth")
        printf '%s\0' "$chat" "${args[@]}" > "$dest/argv.nul"
        status=0
        "$chat" "${args[@]}" > "$dest/response.bytes" 2>"$dest/stderr" || status=$?
        echo "$status" > "$dest/status"
    done < "$cases/cases.jsonl"
    "$grader" "$tok" "$cases" "$panel" "$panel" > "$panel/grade.json"
    date -u +%FT%TZ > "$panel/end"
done
find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
sha256sum --strict --status -c members.sha256
date -u +%FT%TZ > COMPLETE
