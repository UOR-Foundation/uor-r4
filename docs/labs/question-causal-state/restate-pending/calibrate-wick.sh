#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned pending intervention writer}")
prior=$(realpath "${2:?sealed role-slot writer}")
packet=$(dirname "$prior")
binary="$writer/target/release/direct-retry-writer"
prior_binary="$prior/target/release/direct-retry-writer"
reference="$packet/results/slot-bind.json"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$packet/results" && sha256sum -c --quiet raw.sha256 inputs.sha256)
(cd "$packet/capture" && sha256sum -c --quiet CAPTURE.sha256)
artifact=$(awk 'NR == 3 { print $2 }' "$packet/results/inputs.sha256")
input=$(awk 'NR == 4 { print $2 }' "$packet/results/inputs.sha256")
test "$input" = "$packet/capture/home-writer-input.json"

mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$prior_binary" "$artifact" "$input" "$reference" \
    "$packet/results/raw.sha256" "$packet/capture/CAPTURE.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256

"$prior_binary" "$artifact" slot-bind both "$input" > predecessor.json 2> predecessor.stderr
test ! -s predecessor.stderr
cmp "$reference" predecessor.json
for mode in slot-bind pending-force-true pending-force-false; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
    if [[ "$mode" == slot-bind ]]; then
        cmp predecessor.json "$mode.json"
        printf '%s\n' 'slot-bind raw bytes match the archived and replayed predecessor'
    else
        jq -e --argjson forced "${mode#pending-force-}" --slurpfile baseline slot-bind.json \
            -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.summary.json"
        jq -c . "$mode.summary.json"
    fi
done
sha256sum inputs.sha256 ./*.json ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
