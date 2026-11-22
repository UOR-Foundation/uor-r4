#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?candidate writer root}")
prior=$(realpath "${2:?sealed #4169 run root}")
verifier=$(realpath "${3:?native calibration verifier}")
binary=$(realpath "${4:-$writer/target/release/direct-retry-writer}")
previous="$prior/writer-v2/calibration"
artifact=$(awk 'NR == 2 {print $2}' "$previous/inputs.sha256")

mkdir "$writer/calibration-final"
cd "$writer/calibration-final"
(cd "$prior/results" && sha256sum -c --quiet raw.sha256 && sha256sum -c --quiet inputs.sha256) > previous-results.check
(cd "$previous" && sha256sum -c --quiet calibration.sha256 && sha256sum -c --quiet inputs.sha256) > previous-calibration.check
sha256sum "$binary" "$artifact" "$verifier" > inputs.sha256

for population in direct-retry prior-fresh prior-calibration off-role; do
  case "$population" in
    direct-retry) input="$prior/capture/home-writer-input.json" ;;
    prior-fresh) input=$(awk 'NR == 3 {print $2}' "$previous/inputs.sha256") ;;
    prior-calibration) input=$(awk 'NR == 5 {print $2}' "$previous/inputs.sha256") ;;
    off-role) input=$(awk 'NR == 7 {print $2}' "$previous/inputs.sha256") ;;
  esac
  sha256sum "$input" >> inputs.sha256
  for state in nothing home; do
    for mode in baseline form advance both; do
      stem="$population-$state-$mode"
      "$binary" "$artifact" "$state" "$mode" "$input" > "$stem.json" 2> "$stem.stderr"
      case "$population" in
        direct-retry) expected="$prior/results/$mode-$state.json" ;;
        *) expected="$previous/$stem.json" ;;
      esac
      cmp "$stem.json" "$expected"
      printf '%s byte-identical\n' "$stem"
    done
  done
  for arm in native ordinary; do
    stem="$population-$arm-both"
    "$binary" "$artifact" "$arm" both "$input" > "$stem.json" 2> "$stem.stderr"
    jq -e --arg arm "$arm" --slurpfile control "$population-nothing-both.json" \
      -f "$verifier" "$stem.json" > "$stem.check"
    printf '%s pivot and pass prefixes verified\n' "$stem"
  done
done
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
