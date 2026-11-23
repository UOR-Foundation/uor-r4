#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e FIT.utc
test ! -e "$root/results"
test -s packet.json
test -s packet-summary.json
grep -F 'wrong tuple labels and original-source corruption rejected' historical.check
sha256sum --strict -c inherited.sha256 dispatch-inputs.sha256 finite-inputs.sha256 > sealed-dispatch.check
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$root/writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$root/capture/capture-end.utc") < $(cat FIT.utc) ]]
sha256sum FIT.utc FIT.md ORDER.md tuple.jq packet.jq score.jq join.jq summary.jq finite.jq \
  preflight-wick.sh seal-fit-wick.sh grade-wick.sh historical-wick.sh historical.check \
  packet.json packet-summary.json stock-ids.txt dispatch-inputs.sha256 dispatch-inputs.check inherited.sha256 inherited.check \
  sealed-dispatch.check candidate.check capture.check finite-calibration.json finite-inputs.sha256 \
  "$root/writer/CANDIDATE.sha256" "$root/capture/CAPTURE.sha256" \
  > FIT.sha256.pending
sha256sum --strict --quiet -c FIT.sha256.pending
chmod a-w FIT.utc FIT.md FIT.sha256.pending packet.json packet-summary.json dispatch-inputs.sha256
mv -n FIT.sha256.pending FIT.sha256
test ! -e FIT.sha256.pending
