#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned role-slot writer}")
prior=$(realpath "${2:?sealed pending-action writer}")
packet=$(dirname "$prior")
binary="$writer/target/release/direct-retry-writer"
prior_binary="$prior/target/release/direct-retry-writer"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$packet/results" && sha256sum -c --quiet raw.sha256 inputs.sha256)
(cd "$packet/capture" && sha256sum -c --quiet CAPTURE.sha256)

artifact=$(awk 'NR == 3 { print $2 }' "$packet/results/inputs.sha256")
input=$(awk 'NR == 4 { print $2 }' "$packet/results/inputs.sha256")
reference="$packet/results/pending-inferred.json"
annotations="$packet/capture/order-annotations.json"
mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$prior_binary" "$artifact" "$input" "$reference" "$annotations" \
    "$packet/results/raw.sha256" "$packet/capture/CAPTURE.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256

"$prior_binary" "$artifact" pending-inferred both "$input" > frozen.json 2> frozen.stderr
test ! -s frozen.stderr
cmp frozen.json "$reference"
for mode in pending-inferred slot-bind slot-job slot-home; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
    if [[ "$mode" == pending-inferred ]]; then
        cmp frozen.json "$mode.json"
        printf '%s byte-identical\n' "$mode"
    fi
    jq -e --arg mode "$mode" --slurpfile baseline frozen.json --slurpfile notes "$annotations" \
        -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.summary.json"
    jq -c '{mode,rows,attempts,correct_initial,pending_true,pending_false}' "$mode.summary.json"
done
sha256sum inputs.sha256 ./*.json ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
