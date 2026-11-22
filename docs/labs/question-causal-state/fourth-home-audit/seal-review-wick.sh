#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?provide the Wick run}")
prior=$(realpath "${2:?provide the sealed #4151 run}")
audit="$run/audit"
fixture="$run/fixture"

(
  cd "$run"
  sha256sum -c fixture/writer-preflight.sha256 > "$audit/writer-preflight-check.txt"
)
cd "$audit"
test -s cohort.json
test -s source-addresses.json
test -s calibration/summary.json
cmp "$fixture/fourth-home-controls.jsonl" "$fixture/clean-fourth-home-controls.jsonl"
jq -se -L tools -f tools/finite.jq "$fixture/fourth-home-controls.jsonl" > finite.json
jq -se -L tools -f tools/finite.jq "$fixture/clean-fourth-home-controls.jsonl" > clean-finite.json
cmp finite.json clean-finite.json
for state in nothing home; do
  cmp "$fixture/prior-$state-base.json" "$prior/results/populated-$state.json"
  printf '%s base byte-identical to #4151 archive\n' "$state"
  for factor in base entry eos both; do
    cmp "$fixture/prior-$state-$factor.json" "$fixture/clean-prior-$state-$factor.json"
    printf '%s-%s primary and clean calibration byte-identical\n' "$state" "$factor"
  done
done > historical-byte-parity.txt
test -z "$(find "$run/results" -maxdepth 1 -type f -print -quit)"
test ! -e FIT.predispatch.md
review_time=$(date -u +%FT%T.%NZ)
printf '%s\n' "$review_time" > FIT.reviewed.utc
sed "s/{{FIT_REVIEWED_UTC}}/$review_time/" > FIT.predispatch.md
sha256sum FIT.predispatch.md FIT.reviewed.utc ORDER.md tools/* \
  cohort.json source-addresses.json gold.json reference-target/release/third-period-reference \
  train-turns.json train-values.json prior-index-check.txt capture-check.txt \
  preseal-check.txt frozen-inputs-check.txt schema/*.stderr \
  finite.json clean-finite.json historical-byte-parity.txt calibration/summary.json \
  ../capture/PRESEAL.sha256 ../capture/CAPTURE.sha256 ../capture/home-writer-input.json \
  ../fixture/writer-preflight.sha256 writer-preflight-check.txt > PREDISPATCH.sha256
sync -f "$audit"
sha256sum -c PREDISPATCH.sha256 > PREDISPATCH.check.txt
sync -f "$audit"
sha256sum FIT.predispatch.md PREDISPATCH.sha256
cat FIT.reviewed.utc
