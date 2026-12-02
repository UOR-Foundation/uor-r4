#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned pending reader writer}")
packet=$(realpath "${2:?sealed #4185 development packet}")
prior="$packet/writer"
results="$packet/results"
capture="$packet/capture"
binary="$writer/target/release/direct-retry-writer"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$results" && sha256sum -c --quiet raw.sha256 inputs.sha256)
(cd "$capture" && sha256sum -c --quiet CAPTURE.sha256)
artifact=$(awk 'NR == 3 { print $2 }' "$results/inputs.sha256")
input=$(awk 'NR == 4 { print $2 }' "$results/inputs.sha256")
test "$input" = "$capture/home-writer-input.json"

mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$artifact" "$input" "$prior/CANDIDATE.sha256" \
    "$results/raw.sha256" "$results/inputs.sha256" "$capture/CAPTURE.sha256" \
    "$capture/action-annotations.json" "$writer/verify-calibration.jq" > inputs.sha256

run_arm() {
    local mode=$1
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
    if [[ "$mode" != pending-reader ]]; then
        cmp "$results/$mode.json" "$mode.json"
        sha256sum "$mode.json"
    fi
}
modes=(slot-bind pending-force-true pending-force-false pending-reader)
pids=()
for mode in "${modes[@]}"; do
    run_arm "$mode" > "$mode.replay" 2>&1 &
    pids+=("$!")
done
status=0
for pid in "${pids[@]}"; do
    wait "$pid" || status=1
done
test "$status" -eq 0
cat slot-bind.replay pending-force-true.replay pending-force-false.replay

jq -e --slurpfile slot slot-bind.json --slurpfile yes pending-force-true.json \
    --slurpfile no pending-force-false.json --slurpfile expected "$capture/action-annotations.json" \
    -f "$writer/verify-calibration.jq" pending-reader.json > pending-reader.summary.json
cat pending-reader.summary.json
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.replay > calibration.sha256
sha256sum -c --quiet calibration.sha256
