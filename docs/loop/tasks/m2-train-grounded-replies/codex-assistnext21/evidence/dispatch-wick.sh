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
# This recipe replays the sealed comparison. Bind the supplied paths to the
# recorded input identities before executing either binary.
expected=(
  d29bb48c6a0b02ebd9bdfbcbd29d5cc0cd54549238cd9d0ac8234304bb835643
  839861686e2535d33acc3c514f91129c665f5be04ed8033ee31d93b0cf2971a6
  2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
  767dc6dd968adf5aac56b7d4daa2c58d037de24fa31108d781baa06676e04c1d
  7876c262d720a9871e1421df7d95596d57d6b19d1a84864e66de6abf1bf691ab
)
diff -u <(printf '%s\n' "${expected[@]}") <(awk '{print $1}' inputs.sha256)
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
