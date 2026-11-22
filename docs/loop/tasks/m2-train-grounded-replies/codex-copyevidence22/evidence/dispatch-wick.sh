#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "$1")
fit=$(realpath "$2")
cd "$run"
# The independent FIT includes an absolute manifest of the actual inputs,
# the auditor's approval, the calibration checks, and the sealed capture.
(cd "$(dirname "$fit")" && sha256sum -c "$(basename "$fit")" > /dev/null)
(cd audit && sha256sum -c dispatch-inputs.sha256 > /dev/null)
mapfile -t files < <(cut -c67- audit/dispatch-inputs.sha256)
if (( ${#files[@]} != 4 )); then exit 1; fi
prior=${files[0]}
writer=${files[1]}
artifact=${files[2]}
input=${files[3]}
mkdir results
cd results
sha256sum "$prior" "$writer" "$artifact" "$input" "$fit" > inputs.sha256
rows=$(jq -e '.rows|length|select(.>0)' "$input")
for arm in prior baseline entry advance both wrong stale; do
  for state in nothing home; do
    prefix="$arm-$state"
    date -u +%FT%T.%NZ > "$prefix.start.utc"
    if [[ $arm == prior ]]; then
      "$prior" "$artifact" "$state" authenticated "$input" > "$prefix.json" 2> "$prefix.stderr"
    else
      "$writer" "$artifact" "$state" "$arm" "$input" > "$prefix.json" 2> "$prefix.stderr"
    fi
    date -u +%FT%T.%NZ > "$prefix.end.utc"
    jq -e --argjson n "$rows" 'length==$n and (map(.id)|unique|length)==$n' "$prefix.json" > /dev/null
  done
done
sha256sum {prior,baseline,entry,advance,both,wrong,stale}-{nothing,home}.json > raw.sha256
sha256sum -c raw.sha256
