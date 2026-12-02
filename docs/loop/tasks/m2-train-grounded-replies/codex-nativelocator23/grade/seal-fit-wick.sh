#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
test -s packet.json
test "$(cat annotation-parity.check)" = true
test -s historical.check
sha256sum --strict -c inherited.sha256 dispatch-inputs.sha256 > sealed-dispatch.check
date -u +%FT%T.%NZ > FIT.utc
[[ $(cat "$root/writer/CANDIDATE.utc") < $(cat FIT.utc) ]]
[[ $(cat "$root/capture/capture-end.utc") < $(cat FIT.utc) ]]
sha256sum ORDER.md FIT.md FIT.utc packet.jq score.jq join.jq summary.jq historical-wick.sh preflight-wick.sh \
  seal-fit-wick.sh grade-wick.sh historical.check inherited.sha256 inherited.check candidate.check content-input.check capture.check \
  stock-ids.txt packet.json packet-summary.json annotation-parity.check dispatch-inputs.sha256 dispatch-inputs.check \
  sealed-dispatch.check "$root/writer/CANDIDATE.sha256" "$root/writer/CANDIDATE.utc" "$root/capture/CAPTURE.sha256" \
  > FIT.sha256.pending
sha256sum --strict --quiet -c FIT.sha256.pending
chmod a-w FIT.sha256.pending dispatch-inputs.sha256 FIT.md
mv -n FIT.sha256.pending FIT.sha256
test ! -e FIT.sha256.pending
