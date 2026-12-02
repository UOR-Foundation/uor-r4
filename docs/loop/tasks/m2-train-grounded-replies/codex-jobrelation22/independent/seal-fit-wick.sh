#!/usr/bin/env bash
set -euo pipefail

run=${1:?Wick run root required}
audit="$run/audit"
cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum --strict -c dispatch-inputs.sha256 inherited.sha256 token-pieces.sha256 > seal-inputs.check
jq -e '.rows>0 and (.rows==(.pairs*2)) and (.rows==.same_token_wrong_addresses)' packet-checked.json >/dev/null
date -u +%FT%T.%NZ > FIT.utc
sha256sum ORDER.md FIT.md FIT-protocol.md FIT.utc \
  preflight-wick.sh seal-fit-wick.sh readback-wick.sh packet.jq score.jq \
  compare-arms.jq compare-primary.jq summary.jq \
  inherited.sha256 inherited.check token-pieces.sha256 capture.check training.check \
  packet-checked.json candidate.check writer-source-review.check calibration.check \
  historical-baseline-scored.json historical-veto-scored.json historical-relation-source-scored.json \
  historical-relation-wrong-scored.json historical-primary-parity.json historical-arm-parity.json historical-arm-summary.json \
  dispatch-inputs.sha256 dispatch-inputs.check seal-inputs.check > FIT.sha256
sha256sum --strict -c FIT.sha256
chmod a-w FIT.sha256 dispatch-inputs.sha256 FIT.md
