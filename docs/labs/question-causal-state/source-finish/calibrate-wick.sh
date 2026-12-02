#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed negator-action writer}")
binary="$writer/target/release/direct-retry-writer"
test ! -e "$writer/calibration"
(cd "$prior/calibration" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 2 {print $2}' "$prior/calibration/inputs.sha256")
input=$(awk 'NR == 3 {print $2}' "$prior/calibration/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"

"$binary" "$artifact" bound-negator both "$input" > bound-negator.json 2> bound-negator.stderr
cmp bound-negator.json "$prior/calibration/bound-negator.json"
printf '%s\n' 'bound-negator byte-identical'

for mode in resolve-source defer-finish source-finish wrong-address early-finish; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    jq -e --arg mode "$mode" --slurpfile frozen bound-negator.json \
        -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.check"
    printf '%s checked\n' "$mode"
done

sha256sum "$binary" "$artifact" "$input" "$prior/calibration/calibration.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
