#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?sealed run directory}")
results="$run/results"
audit="$run/audit"
independent="$run/independent"
out="$independent/fresh"
test -e "$results/raw.sha256"
test ! -e "$out"

(
  cd "$audit"
  sha256sum -c FIT.sha256 >/dev/null
  sha256sum -c dispatch-inputs.sha256 >/dev/null
)
(
  cd "$results"
  sha256sum -c inputs.sha256 >/dev/null
  cmp "$audit/dispatch-inputs.sha256" <(head -4 inputs.sha256)
  test "$(wc -l < inputs.sha256)" -eq 5
  test "$(wc -l < raw.sha256)" -eq 14
  for arm in prior baseline entry advance both wrong stale; do
    for state in nothing home; do
      test ! -s "$arm-$state.stderr"
      awk "NR==1 {if (\$1 >= \"$(cat "$arm-$state.end.utc")\") exit 1}" "$arm-$state.start.utc"
    done
  done
)
"$independent/verify.sh" "$run/capture" "$results" "$out"
cd "$out"
jq -se -f ../summarize.jq {prior,baseline,entry,advance,both,wrong,stale}-counts.json > fresh-summary.json
jq -c '[.[]|select(.arm=="both" or .arm=="wrong" or .arm=="stale")|
  {arm,matched:(.matched.overall|{rows,retried,first_exact,returned_exact}), pairs:.matched.pairs,
    endings:[.matched.by_ending[] | {ending, rows:.overall.rows,
      first:.overall.first_exact, returned:.overall.returned_exact, retries:.overall.retried}]}]' fresh-summary.json |
  jq -e 'length==3' >/dev/null
sha256sum fresh-summary.json AUDIT.sha256 ../summarize.jq ../verify-fresh.sh > FRESH.sha256
sha256sum -c FRESH.sha256
