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
bash "$lease" "$run/launches/replay-$arm-$cohort" "$bridge" verify "${captured[1]}" "${captured[2]}" "$raw/rows.jsonl" "$device" "$out"
jq -e '.turns>0 and .slot_and_distance_bit_exact' "$out/slot-parity.json" > /dev/null
