#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
frozen=$(realpath "$2")
traced=$(realpath "$3")
out="$run/results"
mkdir "$out"
cd "$run/capture"
sha256sum -c CAPTURE.sha256 > "$out/capture-verified.txt"
sha256sum -c frozen-inputs.sha256 > "$out/frozen-inputs-verified.txt"
d11=$(awk 'NR==2{print $2}' frozen-inputs.sha256)
cd "$run"
(cd audit && sha256sum -c FIT.sha256) > "$out/review-verified.txt"
sha256sum "$frozen" "$traced" "$d11" capture/home-writer-input.json > "$out/inputs.sha256"
for binary in frozen traced; do
  path=$frozen
  if [[ $binary == traced ]]; then path=$traced; fi
  for state in nothing home; do
    prefix="$out/$binary-$state"
    date -u +%FT%T.%NZ > "$prefix.start.utc"
    "$path" "$d11" "$state" both "$run/capture/home-writer-input.json" > "$prefix.json" 2>"$prefix.stderr"
    date -u +%FT%T.%NZ > "$prefix.end.utc"
    jq -e 'length==128 and (map(.id)|unique|length)==128' "$prefix.json" >/dev/null
  done
done
cd "$out"
sha256sum {frozen,traced}-{nothing,home}.json > raw.sha256
sha256sum -c raw.sha256
