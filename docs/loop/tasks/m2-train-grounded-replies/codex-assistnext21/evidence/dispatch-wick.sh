#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
old=$(realpath "$2")
writer=$(realpath "$3")
receipt=$(realpath "$4")
mkdir "$run/results"
cd "$run/results"
(cd "$(dirname "$receipt")" && sha256sum -c "$(basename "$receipt")") > fit-checked.txt
(cd "$run/capture" && sha256sum -c PRESEAL.sha256 && sha256sum -c CAPTURE.sha256 && sha256sum -c frozen-inputs.sha256) > capture-checked.txt
d11=$(awk 'NR==2{print $2}' "$run/capture/frozen-inputs.sha256")
input="$run/capture/home-writer-input.json"
sha256sum "$old" "$writer" "$d11" "$input" "$receipt" > inputs.sha256
for mode in prior-same prior-swap native next; do
  for state in nothing home; do
    prefix="$mode-$state"
    date -u +%FT%T.%NZ > "$prefix.start.utc"
    if [[ $mode == prior-* ]]; then
      "$old" "$d11" "$state" "${mode#prior-}" "$input" > "$prefix.json" 2> "$prefix.stderr"
    else
      "$writer" "$d11" "$state" "$mode" "$input" > "$prefix.json" 2> "$prefix.stderr"
    fi
    date -u +%FT%T.%NZ > "$prefix.end.utc"
    jq -e 'length==128 and (map(.id)|unique|length)==128' "$prefix.json" > /dev/null
  done
done
sha256sum {prior-same,prior-swap,native,next}-{nothing,home}.json > raw.sha256
sha256sum -c raw.sha256
