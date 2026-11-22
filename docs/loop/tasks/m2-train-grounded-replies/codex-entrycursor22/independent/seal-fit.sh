#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?entry cursor run directory}")
prior=$(realpath "${2:?frozen copy evidence run directory}")
artifact=$(realpath "${3:?D11 artifact}")
cd "$run/audit"
test ! -e FIT.sha256
jq -e '.rows == 256 and .pairs == 128 and .endings == ["now","present"] and
  .first_reply_lengths == [13] and .second_stops == [{kind:"eos",rows:256}]' capture-independent.json >/dev/null
jq -e '.total.baseline.rows == 768 and .total.direct.rows == 768 and
  all(.fixed[]; (.endings[] | select(.ending=="job") |
    .direct.first_direct == 0 and .paired.first_regressions == 0 and .paired.retained_regressions == 0) and
    (.endings[] | select(.ending=="now" or .ending=="present") |
      .direct.first_direct > 0 and .direct.first_direct == .direct.first_direct_released))' \
  independent/historical/counts.json >/dev/null
(cd independent/historical && sha256sum -c AUDIT.sha256) > historical-independent.check
sha256sum -c frozen-source.sha256 > frozen-source.check
(cd ../capture && sha256sum -c CAPTURE-IDENTITIES.sha256 SUPPLEMENTARY.sha256 git-novelty.sha256) > capture-identity.check
(cd ../writer && sha256sum -c source-and-binary.sha256) > candidate-source.check

# These are the physical inputs in the exact order the dispatcher consumes.
sha256sum "$prior/writer/target/release/copy-evidence-writer" \
  "$run/writer/target/release/entry-cursor-writer" \
  "$artifact" "$run/capture/home-writer-input.json" > dispatch-inputs.sha256
sha256sum -c dispatch-inputs.sha256 > dispatch-inputs.check
date -u +%FT%TZ > FIT.utc
sha256sum FIT.md FIT.utc reviewed-order.md dispatch-inputs.sha256 dispatch-inputs.check \
  capture-independent.check capture-independent.json capture-identity.check \
  predecessor-fit.check predecessor-raw.check candidate-source.check candidate-calibration.check \
  candidate-tests.check off-role.check frozen-source.sha256 frozen-source.check historical-independent.check \
  ../capture/{CAPTURE-IDENTITIES,STOCK,CAPTURE,QUESTION,PRESEAL}.sha256 \
  ../writer/{source-and-binary,calibration/calibration}.sha256 \
  independent/historical/{AUDIT.sha256,counts.json} \
  independent/{capture.jq,readback.jq,native.jq,native-pairs.jq,counts.jq,verify-capture.sh,verify-passes.sh,verify-fresh.sh,seal-fit.sh} > FIT.sha256
sha256sum -c FIT.sha256
