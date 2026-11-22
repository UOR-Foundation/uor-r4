#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?sealed run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
cd "$run/audit"
sha256sum -c FIT.sha256 >/dev/null
sha256sum -c dispatch-inputs.sha256 >/dev/null
cd "$run/results"
sha256sum -c inputs.sha256 raw.sha256 >/dev/null
cmp ../audit/dispatch-inputs.sha256 <(head -4 inputs.sha256)
test "$(wc -l < inputs.sha256)" -eq 5
test "$(wc -l < raw.sha256)" -eq 6
for arm in prior baseline direct; do
  for state in nothing home; do
    test ! -s "$arm-$state.stderr"
    start=$(cat "$arm-$state.start.utc")
    finish=$(cat "$arm-$state.end.utc")
    [[ $start < $finish ]]
  done
done
"$recipes/verify-passes.sh" "$run/capture" "$run/results" "$run/results" prior "$run/audit/independent/fresh"
out="$run/audit/independent/fresh"
cd "$out"
sha256sum "$recipes/verify-fresh.sh" ../../FIT.sha256 ../../../results/inputs.sha256 \
  ../../../results/raw.sha256 AUDIT.sha256 counts.json > FRESH.sha256
sha256sum -c FRESH.sha256
