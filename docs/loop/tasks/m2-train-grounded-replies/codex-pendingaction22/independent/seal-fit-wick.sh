#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum --strict -c dispatch-inputs.sha256 inherited.sha256 token-pieces.sha256 > seal-inputs.check
jq -e '.count==512 and .order_pairs==256 and .repeat_pairs==256 and .terminal_pairs==256' packet-checked.json >/dev/null
test -s candidate-source.check
test -s calibration.check
date -u +%FT%T.%NZ > FIT.utc
sha256sum ORDER.md FIT.md FIT-protocol.md FIT.utc \
  preflight-wick.sh calibrate-readback-wick.sh seal-fit-wick.sh readback-wick.sh packet.jq score.jq join.jq \
  compare-primary.jq summary.jq inherited.sha256 inherited.check token-pieces.sha256 \
  capture.check training.check stock-id-exits.txt stock-id-transcripts.txt \
  packet-checked.json candidate.check candidate-source.check calibration.check calibration-origin.check calibration.sha256 calibration.json \
  dispatch-inputs.sha256 dispatch-inputs.check seal-inputs.check > FIT.sha256
sha256sum --strict -c FIT.sha256
chmod a-w FIT.sha256 dispatch-inputs.sha256 FIT.md
