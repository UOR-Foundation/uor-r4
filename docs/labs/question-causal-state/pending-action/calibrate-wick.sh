#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned pending-action writer}")
prior=$(realpath "${2:?sealed job-relation writer}")
binary="$writer/target/release/direct-retry-writer"
prior_binary="$prior/target/release/direct-retry-writer"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$prior/calibration" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 2 { print $2 }' "$prior/calibration/inputs.sha256")
input=$(awk 'NR == 3 { print $2 }' "$prior/calibration/inputs.sha256")
reference="$prior/calibration/relation-veto.json"
mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$prior_binary" "$artifact" "$input" "$reference" \
    "$writer/verify-calibration.jq" > inputs.sha256

"$prior_binary" "$artifact" relation-veto both "$input" > frozen.json 2> frozen.stderr
cmp frozen.json "$reference"
for mode in relation-veto pending-none pending-job pending-inferred; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
    if [[ "$mode" == relation-veto ]]; then
        cmp frozen.json "$mode.json"
        printf '%s byte-identical\n' "$mode"
    else
        jq -e --arg mode "$mode" --slurpfile frozen frozen.json --slurpfile input "$input" \
            -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.summary.json"
        printf '%s checked\n' "$mode"
    fi
done
test ! -s frozen.stderr
sha256sum inputs.sha256 ./*.json ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
