#!/usr/bin/env bash
# Invoke through the same open-GPU lease used by the fit once serving is sealed.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
models=$(realpath "${1:?sealed quartet artifacts}")
served=$(realpath "${2:?sealed ordinary captures}")
out=$(realpath -m "${3:?new parity directory}")
on_wick
case "$out" in "$root"/ordinary-parity-*) ;; *) exit 2 ;; esac
bridge="$joint/input/window-bridge"
device="$previous/bridge-replay-v1/window-device-int"
device_sha=ebfcc40ff6b1bc3d50538853e7ebde2024b3c33c7358c0915b933c95ce286c62
check_hash 6519d79ae08f6dab785990f9a1a69b67958dc20968096fd77ed06f8253072b46 "$bridge"
check_hash "$device_sha" "$device"
check_hash "$codec_sha" "$codec"
(cd "$previous/bridge-replay-v1" && sha256sum --strict --quiet -c CUDA-INT-SOURCES.sha256)
(cd "$models" && sha256sum --strict --quiet -c packaged.sha256)
(cd "$served" && sha256sum --strict --quiet -c serving.sha256)
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
export CUDA_DISABLE_PTX_JIT=1
nvidia-smi -i 0 --query-gpu=name,compute_cap,uuid,driver_version,memory.free --format=csv,noheader > "$out/gpu.csv"
awk -F ', *' '$1=="NVIDIA GeForce RTX 4090" && $2=="8.9" &&
    $3=="GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41" && $4=="595.99.02" {ok=1} END {exit !ok}' "$out/gpu.csv"
"$device" finite | tee "$out/finite.log"
while read -r arm; do
    (cd "$models/$arm" && sha256sum --strict --quiet -c models.sha256)
    for fold in {0..8}; do
        cohort="$arm-dev/fold-$fold"
        expected=64
        if [[ $fold == 8 ]]; then
            cohort="$arm-regress/fold-$fold"
            expected=16
        fi
        capture="$served/$cohort"
        treatment="$models/$arm/fold-$fold/ordered-all.d11"
        (cd "$capture" && sha256sum --strict --quiet -c readback.sha256)
        (cd "$capture/raw" && sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
        rows="$capture/raw/rows.jsonl"
        native="$out/$arm-fold-$fold"
        artifact_sha=$(digest "$treatment")
        capture_sha=$(digest "$rows")
        grep -Fqx "$artifact_sha  $treatment" "$capture/raw/dispatch.sha256"
        grep -Fqx "$client_sha  $client" "$capture/raw/dispatch.sha256"
        grep -Fqx "$codec_sha  $codec" "$capture/raw/dispatch.sha256"
        before=$(date +%s%N)
        "$bridge" verify "$treatment" "$codec" "$rows" "$device" "$native" > "$native.log" 2>&1
        wall_ns=$(( $(date +%s%N) - before ))
        jq -ec --arg arm "$arm" --argjson fold "$fold" --arg artifact "$artifact_sha" --arg capture "$capture_sha" \
            --arg codec "$codec_sha" --arg device "$device_sha" --argjson expected "$expected" --argjson wall_ns "$wall_ns" \
            --slurpfile slots "$native/slot-parity.json" --slurpfile trace "$rows" \
            --slurpfile detail "$native/replay-rows.json" '
            select(.artifact_sha256==$artifact and .trace_sha256==$capture and .tokenizer_sha256==$codec and
                .captured==$expected and .reached_turns==([$trace[]|.record.turns|length]|add) and
                .unreached_turns==([$trace[]|.record.requested_turns-(.record.turns|length)]|add) and
                all(.devices[];.device_executable_sha256==$device) and
                ($slots|length)==1 and $slots[0].slot_and_distance_bit_exact and $slots[0].turns==.reached_turns and
                ($detail|length)==1 and ($detail[0]|length)==.reached_turns and
                ([$detail[0][].learned_steps]|add)==.learned_steps and
                ([$detail[0][]|select(.fallback)]|length)==.fallback_turns and
                ([$detail[0][]|select(.release_reached)]|length)==.release_reached) |
            {arm:$arm,fold:$fold,conversations:.captured,reached_turns,unreached_turns,learned_steps,fallback_turns,
             release_reached,wall_ns:$wall_ns,device_us:([.devices[].device_invocation_elapsed_us]|add),
             artifact_sha256,trace_sha256,tokenizer_sha256,device_sha256:$device,slot_and_distance_bit_exact:true}' \
            "$native/verify.json" >> "$out/cohorts.jsonl"
    done
done < "$models/arms.txt"
jq -se --argjson arms "$(wc -l < "$models/arms.txt")" '
    def totals: {cohorts:length,conversations:(map(.conversations)|add),reached_turns:(map(.reached_turns)|add),
      unreached_turns:(map(.unreached_turns)|add),learned_steps:(map(.learned_steps)|add),
      fallback_turns:(map(.fallback_turns)|add),release_reached:(map(.release_reached)|add),
      wall_ns:(map(.wall_ns)|add),device_us:(map(.device_us)|add),slot_and_distance_bit_exact:all(.[];.slot_and_distance_bit_exact)};
    select(length==$arms*9 and (map(.conversations)|add)==$arms*528) |
    {total:totals,by_arm:(group_by(.arm)|map({key:.[0].arm,value:totals})|from_entries),cohorts:.}' \
    "$out/cohorts.jsonl" > "$out/summary.json"
date -u +%FT%T.%NZ > "$out/complete.utc"
sha256sum "$0" "$bridge" "$device" "$codec" "$models/packaged.sha256" "$served/serving.sha256" > "$out/inputs.sha256"
(cd "$out" && find . -type f ! -name replay.sha256 -print0 | sort -z | xargs -0 sha256sum) > "$out/replay.sha256"
