#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
store=$(dirname "$run")
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
jq -e '.count==512 and .cubes==16 and .pairs=={repeat:256,wording_quartets:128,order:256,terminal:256}' packet-checked.json >/dev/null
jq -e '.cases==512 and all(.phases[];.overall|length==5)' calibration/summary.json >/dev/null
test -s candidate.check
test -s candidate-source.check
test -s calibration.check
test -s capture.check
test -s training.check
sha256sum \
  "$store/20261122-codex-role-slot/writer/target/release/direct-retry-writer" \
  "$run/writer/target/release/direct-retry-writer" \
  "$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11" \
  "$run/capture/home-writer-input.json" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 inherited.sha256 > dispatch-inputs.check
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$run/writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$run/capture/capture-end.utc") < $(cat FIT.utc) ]]
sha256sum ORDER.md FIT.md FIT.utc preflight-wick.sh seal-fit-wick.sh readback-wick.sh \
  packet.jq score.jq combine.jq summary.jq compare-primary.jq \
  dispatch-inputs.sha256 dispatch-inputs.check inherited.sha256 inherited.check pieces.check \
  capture.check training.check stock-id-exits.txt stock-id-transcripts.txt packet-checked.json \
  candidate.check candidate-source.check calibration.check calibration-audit.sha256 \
  calibration/summary.json > FIT.sha256.pending
sha256sum --strict -c FIT.sha256.pending
chmod a-w FIT.sha256.pending dispatch-inputs.sha256 FIT.md
mv -n FIT.sha256.pending FIT.sha256
test ! -e FIT.sha256.pending
