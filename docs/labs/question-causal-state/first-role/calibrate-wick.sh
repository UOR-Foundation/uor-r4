#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed source-finish writer}")
binary="$writer/target/release/direct-retry-writer"
test ! -e "$writer/calibration"
(cd "$prior/calibration" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 2 {print $2}' "$prior/calibration/inputs.sha256")
input=$(awk 'NR == 3 {print $2}' "$prior/calibration/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"

"$binary" "$artifact" source-finish both "$input" > source-finish.json 2> source-finish.stderr
cmp source-finish.json "$prior/calibration/source-finish.json"
printf '%s\n' 'source-finish byte-identical'

for mode in first-neutral first-role first-inverted first-job first-home first-stored; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    jq -e --arg mode "$mode" --slurpfile frozen source-finish.json \
        -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.check"
    printf '%s checked\n' "$mode"
done

sha256sum "$binary" "$artifact" "$input" "$prior/calibration/calibration.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
