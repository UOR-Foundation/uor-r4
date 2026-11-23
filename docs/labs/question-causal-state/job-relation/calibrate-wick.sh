#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned job-relation writer}")
prior=$(realpath "${2:?sealed role-handoff writer}")
history=$(dirname "$prior")
binary="$writer/target/release/direct-retry-writer"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$history/results" && sha256sum -c --quiet inputs.sha256)
historical="$(awk 'NR == 3 { print $2 }' "$history/results/inputs.sha256")"
input="$history/capture/home-writer-input.json"
frozen="$history/results/handoff-key.json"
(
    cd "$history/results"
    awk '$2 == "handoff-key.json"' raw.sha256 | sha256sum -c --quiet
)
mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$historical" "$input" "$frozen" \
    "$history/results/inputs.sha256" "$history/results/raw.sha256" \
    "$writer/verify-calibration.jq" > inputs.sha256

for mode in handoff-key relation-veto relation-source relation-wrong; do
    "$binary" "$historical" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
    if [[ "$mode" == handoff-key ]]; then
        cmp "$mode.json" "$frozen"
        printf '%s byte-identical\n' "$mode"
    else
        jq -e --arg mode "$mode" --slurpfile baseline handoff-key.json --slurpfile inputs "$input" \
            -f "$writer/verify-calibration.jq" "$mode.json" > "$mode.summary.json"
        printf '%s checked\n' "$mode"
    fi
done

sha256sum inputs.sha256 ./*.json ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
