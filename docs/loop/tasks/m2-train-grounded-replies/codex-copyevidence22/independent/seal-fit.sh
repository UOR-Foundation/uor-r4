#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?copy evidence run directory}")
preceding=$(realpath "${2:?predecessor directory}")
artifact=$(realpath "${3:?fixed D11 artifact}")
cd "$run/audit"
test ! -e FIT.sha256
test "$(wc -l < capture-independent.check)" -gt 384
jq -e '.rows==384 and .pairs==192 and .first_reply_lengths==[13]' capture-independent.json >/dev/null
for state in nothing home; do
  cmp "historical-prior-$state.parity" "historical-baseline-$state.parity"
  for arm in both wrong stale; do
    jq -e --arg arm "$arm" '.rows==24 and
      (.by_ending[]|select(.ending=="job")|
        .first.entry_offered==8 and .first.advance_offered==33 and
        (if $arm=="both" then
           .retries==0 and .first.entry_accepted==8 and .first.advance_accepted==33
         elif $arm=="wrong" then
           .retries==8 and .first.entry_rejected==8 and .first.advance_accepted==33
         else .retries==8 and .first.entry_accepted==8 and .first.advance_rejected==33 end))' \
      "../independent/historical-control/$arm-$state.controls.json" >/dev/null
  done
done
(
  cd ../independent/historical-control
  sha256sum -c AUDIT.sha256
) > historical-control.check
(cd ../writer && sha256sum -c source-and-binary.sha256) > candidate-source.check
(cd ../writer/calibration && sha256sum -c calibration.sha256) > candidate-calibration.check
  grep -E '^test result: ok\. 86 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;' \
  ../writer/final-runtime-tests.log > candidate-tests.check

# The parent dispatcher reads the paths in this order.
sha256sum "$preceding/writer/target/release/is-witness-writer" \
  "$run/writer/target/release/copy-evidence-writer" "$artifact" "$run/capture/home-writer-input.json" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc reviewed-order.md dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check capture-independent.json predecessor-fit.check predecessor-raw.check \
  predecessor-writer.check predecessor-counts.json historical-{prior,baseline}-{nothing,home}.parity \
  historical-control/inputs.sha256 historical-control/raw.sha256 historical-control.check \
  candidate-{source,calibration,tests}.check \
  ../capture/{STOCK,CAPTURE,QUESTION}.sha256 ../writer/source-and-binary.sha256 \
  ../writer/calibration/calibration.sha256 ../independent/historical-control/AUDIT.sha256 \
  ../independent/{capture.jq,trace.jq,evidence.jq,counts.jq,verify.sh,seal-fit.sh} > FIT.sha256
sha256sum -c FIT.sha256
