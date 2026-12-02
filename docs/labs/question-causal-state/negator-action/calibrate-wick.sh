#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?frozen final-clause writer}")
binary="$writer/target/release/direct-retry-writer"
test ! -e "$writer/calibration"
(cd "$prior/calibration" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR==3 {print $2}' "$prior/calibration/inputs.sha256")
input=$(awk 'NR==4 {print $2}' "$prior/calibration/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"
for mode in native nothing home carry disabled inverted carry-stop carry-home ordinary clause; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    cmp "$mode.json" "$prior/calibration/$mode.json"
    printf '%s byte-identical\n' "$mode"
done
for mode in action-buffer global-negator bound-negator; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    jq -e --arg mode "$mode" --slurpfile frozen clause.json -f "$writer/verify-calibration.jq" \
        "$mode.json" > "$mode.check"
    printf '%s checked\n' "$mode"
done
sha256sum "$binary" "$artifact" "$input" "$prior/calibration/calibration.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
