#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned role-handoff writer}")
prior=$(realpath "${2:?sealed first-role writer}")
binary="$writer/target/release/direct-retry-writer"
(cd "$prior/calibration" && sha256sum -c --quiet calibration.sha256 inputs.sha256)
artifact=$(awk 'NR == 2 { print $2 }' "$prior/calibration/inputs.sha256")
input=$(awk 'NR == 3 { print $2 }' "$prior/calibration/inputs.sha256")
mkdir "$writer/calibration"
cd "$writer/calibration"

for mode in source-finish first-neutral first-role first-inverted first-job first-home first-stored; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    cmp "$mode.json" "$prior/calibration/$mode.json"
    printf '%s byte-identical\n' "$mode"
done

for mode in role-eligible home-handoff role-handoff handoff-wrong handoff-home handoff-key handoff-bad-key; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    jq -e --arg mode "$mode" --slurpfile inputs "$input" \
        --slurpfile frozen_stored first-stored.json --slurpfile frozen_home first-home.json \
        -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.check"
    printf '%s checked\n' "$mode"
done

sha256sum "$binary" "$artifact" "$input" "$prior/calibration/calibration.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
