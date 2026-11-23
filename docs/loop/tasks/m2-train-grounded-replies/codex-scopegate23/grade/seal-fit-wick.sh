#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e FIT.utc
test ! -e "$root/results"
sha256sum --strict -c inherited.sha256 dispatch-inputs.sha256
grep -F 'controlled period-source and consumed-bit corruption were rejected' historical.check
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md ORDER.md packet.jq score.jq join.jq summary.jq trajectories.jq historical-wick.sh historical.check \
  preflight-wick.sh seal-fit-wick.sh grade-wick.sh packet.json packet-summary.json dispatch-inputs.sha256 \
  inherited.sha256 candidate.check capture.check > FIT.sha256
sha256sum --strict -c FIT.sha256
chmod a-w FIT.utc FIT.md FIT.sha256 packet.json packet-summary.json dispatch-inputs.sha256
