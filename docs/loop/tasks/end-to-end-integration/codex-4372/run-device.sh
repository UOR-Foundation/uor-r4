#!/usr/bin/env bash
# Run the registered reference on Wick. All inputs are immutable and separately pinned.
set -euo pipefail
umask 077
: "${WICK_RUN:?new private Wick unit root}"
: "${RELEASE_TAPE:?directory with verified pairs.jsonl}"
: "${CARRY_ROOT:?verified codex-4360 root}"
: "${WEIGHTS_ROOT:?verified codex-4371 root}"
cd "$WICK_RUN"
test ! -e physical
mkdir physical
cd physical
exec 9<>"$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
flock -n 9 || { echo 'Wick GPU lease occupied' >&2; exit 75; }
nvidia-smi --query-gpu=name,uuid,compute_cap,memory.used,memory.free --format=csv,noheader > device.csv
grep -q 'RTX 4090.*8.9' device.csv
test "$(wc -l <device.csv)" -eq 1
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
runner="$CARRY_ROOT/run/device-v2"
cubin="$CARRY_ROOT/run/probe-final.sm89.cubin"
parent="$CARRY_ROOT/assets/model.uorbfy03"
fixture="$CARRY_ROOT/assets/historical.json"
check() { printf '%s  %s\n' "$1" "$2" | sha256sum -c - >> inputs.log; }
check 060656123fbbf80d9498db30d9ee2d799eb3a642768836b0e1b2d1ed5804c6d9 "$runner"
check 8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713 "$cubin"
check 20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589 "$parent"
check dcc3019546fd1fe6e272aa71a64d694db2754b946bc82638f64b19671e47d04d "$fixture"
check 612073175248d50568dbb43e060d9bfcc6ed1efee6ae19745d24a3ded509f510 "$RELEASE_TAPE/pairs.jsonl"
check 5d217b5376e5e45e28b8939ddfdc45f8ed76b37554b009bce15ebc8dd42dc592 "$RELEASE_TAPE/provenance.jsonl"
export CUDA_DISABLE_PTX_JIT=1
export CUDA_VISIBLE_DEVICES=0
"$runner" --finite "$cubin" > finite.json
jq -e '.finite=="PASS" and .gpu_cc==[8,9] and .finite_transitions_checked==27 and .label_independence' finite.json >/dev/null
"$runner" --historical "$cubin" "$parent" "$fixture" > historical.json
jq -e '.historical=="PASS" and .greedy_ids_checked==128 and .q48_masses_checked==128 and .batched_greedy_ids_checked==128' historical.json >/dev/null
for arm in zero paired; do
    model="$WEIGHTS_ROOT/$arm/received/verified/matched-human-weights/train/steps/0089/model.uorbfy03"
    if [[ "$arm" == zero ]]; then
        check 16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add "$model"
    else
        check 1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e "$model"
    fi
    date -u +%FT%TZ > "$arm.start"
    "$runner" "$cubin" "$model" "$RELEASE_TAPE/pairs.jsonl" 1 1 > "$arm.rows.partial" 2> "$arm.device.json"
    test "$(wc -l < "$arm.rows.partial")" -eq 177
    mv "$arm.rows.partial" "$arm.rows.jsonl"
    date -u +%FT%TZ > "$arm.end"
done
sha256sum *.json *.jsonl *.csv *.log *.start *.end >members.sha256
sha256sum -c members.sha256 >verified.txt
date -u +%FT%TZ >COMPLETE
