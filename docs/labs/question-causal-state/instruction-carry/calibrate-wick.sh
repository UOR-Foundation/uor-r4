#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed #4170 run}")
binary="$writer/target/release/direct-retry-writer"
artifact=$(awk 'NR == 3 {print $2}' "$prior/results/inputs.sha256")
input="$prior/capture/home-writer-input.json"
checker="$writer/verify-calibration.jq"
mkdir "$writer/calibration"
cd "$writer/calibration"

(cd "$prior/results" && sha256sum -c --quiet raw.sha256 && sha256sum -c --quiet inputs.sha256) > prior-results.check
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256) > candidate.check
sha256sum "$artifact" "$binary" "$input" "$checker" > inputs.sha256

for arm in native ordinary nothing home carry disabled inverted carry-stop carry-home; do
    "$binary" "$artifact" "$arm" both "$input" > "$arm.json" 2> "$arm.stderr"
    case "$arm" in
        native|ordinary|nothing|home)
            cmp "$arm.json" "$prior/results/$arm.json"
            printf '%s byte-identical\n' "$arm" ;;
        *)
            jq -e --arg arm "$arm" --slurpfile control native.json --slurpfile placed nothing.json \
                -f "$checker" "$arm.json" > "$arm.check"
            printf '%s checked through physical restore\n' "$arm" ;;
    esac
done
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
