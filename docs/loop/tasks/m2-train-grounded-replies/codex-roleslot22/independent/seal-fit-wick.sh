#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum --strict -c dispatch-inputs.sha256 inherited.sha256 > seal-inputs.check
jq -e '.count==512 and .cubes==32 and .pairs=={mention:256,order:256,repeat:256,terminal:256}' packet-checked.json >/dev/null
test -s candidate-source.check
test -s calibration.check
[[ $(cat "$run/writer/CANDIDATE.utc") < $(date -u +%FT%T.%NZ) ]]
date -u +%FT%T.%NZ > FIT.utc
sha256sum ORDER.md FIT.md FIT.utc preflight-wick.sh seal-fit-wick.sh readback-wick.sh \
  packet.jq score.jq combine.jq summary.jq compare-primary.jq state-parity.jq \
  dispatch-inputs.sha256 dispatch-inputs.check inherited.sha256 inherited.check seal-inputs.check \
  capture.check training.check stock-id-exits.txt stock-id-transcripts.txt packet-checked.json \
  candidate.check candidate-source.check calibration.check calibration-state-parity.json \
  calibration-summary.json calibration-audit.sha256 > FIT.sha256
sha256sum --strict -c FIT.sha256
chmod a-w FIT.sha256 dispatch-inputs.sha256 FIT.md
