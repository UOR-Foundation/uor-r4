#!/usr/bin/env bash
# Replay the actual ordinary transcript. The device reads its policy words directly from the sealed D11.
set -euo pipefail
test "$#" -eq 7
run=$(realpath "$1")
arm=$2
cohort=$3
raw=$(realpath "$4")
bridge=$(realpath "$5")
device=$(realpath "$6")
out=$(realpath -m "$7")
case "$arm" in native-all|native-left|native-right|ordered-all|ordered-right|ordered-left|permuted-all) ;; *) exit 2;; esac
case "$cohort" in held|regress|stops) ;; *) exit 2 ;; esac
(cd "$raw" && sha256sum --strict --quiet -c dispatch.sha256 raw.sha256)
(cd "$run/models-v1" && sha256sum --strict --quiet -c models.sha256)
test ! -s "$raw/failure-ids.txt"
mapfile -t captured < <(awk 'NR<=3 {print $2}' "$raw/dispatch.sha256")
test "$(realpath "${captured[1]}")" = "$run/models-v1/$arm.d11"
lease=$(realpath "$(dirname "$0")/../codex-4267/device-wick.sh")
# The physical GPU is shared. Busy probes never mutate a finished launch or a model.
attempt=0
while :; do
    while test -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"; do sleep 15; done
    attempt=$((attempt+1))
    launch="$run/launches/replay-$arm-$cohort-$(date -u +%Y%m%dT%H%M%S)-$attempt"
    code=0
    bash "$lease" "$launch" "$bridge" verify "${captured[1]}" "${captured[2]}" "$raw/rows.jsonl" "$device" "$out" || code=$?
    if [[ $code == 0 ]]; then break; fi
    if [[ $code != 75 || ! -s "$launch/unavailable.txt" ]]; then exit "$code"; fi
    sleep 15
done
jq -e '.turns>0 and .slot_and_distance_bit_exact' "$out/slot-parity.json" > /dev/null
