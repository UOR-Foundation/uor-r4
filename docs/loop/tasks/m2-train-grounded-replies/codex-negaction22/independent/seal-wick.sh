#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
prev=$(realpath "$2")
artifact=$(realpath "$3")
cd "$r/audit"
test ! -e FIT.sha256
./preflight-wick.sh "$r" "$prev" "$artifact"
date -u +%FT%T.%NZ > FIT.utc
sha256sum ORDER.md FIT.md FIT-protocol.md FIT.utc ./*.sh ./*.jq \
  dispatch-inputs.sha256 dispatch-inputs.check prior-fit.check writer-source.check packet-seals.check \
  packet-checked.json novelty-checked.json stock-checked.json stock-index.json token-pieces.json bank.json \
  calibration-legacy.check calibration-{action-buffer,global-negator,bound-negator}.json \
  "$r/writer/CANDIDATE.sha256" "$r/capture/NEGATOR-ACTION-CAPTURE.sha256" \
  "$r/analysis/dispatch-wick.sh" > FIT.pending
sha256sum -c --quiet FIT.pending
mv FIT.pending FIT.sha256
chmod a-w FIT.sha256 dispatch-inputs.sha256
