#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
predecessor=$(realpath "$2")
writer=$(realpath "$3")
receipt=$(realpath "$4")
sealed=$(dirname "$receipt")
results="$run/results"
mkdir "$results"
(cd "$sealed" && sha256sum -c "$(basename "$receipt")") > "$results/fit-check.txt"
(cd "$run/capture" && sha256sum -c PRESEAL.sha256 && sha256sum -c CAPTURE.sha256 && sha256sum -c frozen-inputs.sha256) > "$results/input-check.txt"
d11=$(awk 'NR==2{print $2}' "$run/capture/frozen-inputs.sha256")
input="$run/capture/home-writer-input.json"
cd "$results"
sha256sum "$writer" "$predecessor" "$d11" "$input" "$receipt" > inputs.sha256
for mode in frozen native same swap; do
  for state in nothing home; do
    p="$mode-$state"
    date -u +%FT%T.%NZ > "$p.start.utc"
    if [ "$mode" = frozen ]; then
      "$predecessor" "$d11" "$state" both "$input" > "$p.json" 2> "$p.stderr"
    else
      "$writer" "$d11" "$state" "$mode" "$input" > "$p.json" 2> "$p.stderr"
    fi
    date -u +%FT%T.%NZ > "$p.end.utc"
    jq -e 'length==128 and (map(.id)|unique|length)==128' "$p.json" >/dev/null
  done
done
sha256sum {frozen,native,same,swap}-{nothing,home}.json > raw.sha256
sha256sum -c raw.sha256
