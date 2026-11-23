#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?diagnostic run root required}")
store=$(dirname "$run")
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
jq -e '.count==1024 and .factor_blocks==256 and .cells==64 and
  .pairs=={repeat:512,scope:512,job:512,location:512}' packet-checked.json >/dev/null
for evidence in inherited.check capture.check candidate.check candidate-source.check historical-calibration.check \
  historical/readback.json independent-reference.check source-review.check; do
  test -s "$evidence"
done
sha256sum \
  "$store/20261122-codex-pending-reader/writer/target/release/direct-retry-writer" \
  "$run/writer/target/release/direct-retry-writer" \
  "$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11" \
  "$run/capture/home-writer-input.json" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 inherited.sha256 > dispatch-inputs.check
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$run/writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$run/capture/capture-end.utc") < $(cat FIT.utc) ]]
sha256sum ORDER.md FIT.md FIT.utc preflight-wick.sh seal-fit-wick.sh readback-wick.sh \
  packet.jq score.jq combine.jq summary.jq compare-primary.jq source-review.check \
  dispatch-inputs.sha256 dispatch-inputs.check inherited.sha256 inherited.check \
  capture.check stock-id-exits.txt stock-id-transcripts.txt packet-checked.json packet-summary.json \
  independent-reference.check candidate.check candidate-source.check historical-calibration.check \
  historical/readback.json > FIT.sha256.pending
sha256sum --strict -c FIT.sha256.pending
chmod a-w FIT.sha256.pending dispatch-inputs.sha256 FIT.md
mv -n FIT.sha256.pending FIT.sha256
test ! -e FIT.sha256.pending
