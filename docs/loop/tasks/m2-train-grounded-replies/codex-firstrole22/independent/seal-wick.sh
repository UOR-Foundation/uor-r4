#!/usr/bin/env bash
set -euo pipefail
run=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-first-role
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-final.check
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.md ORDER.md FIT-protocol.md FIT.utc dispatch-inputs.sha256 dispatch-inputs.check \
  dispatch-final.check packet.jq preflight-wick.sh score.jq summary.jq contrasts.jq readback-wick.sh seal-wick.sh \
  packet-checked.json records.json script-index.json prior-manifests.json inherited.sha256 inherited.check \
  capture.check candidate.check packet-sources.sha256 packet-sources.check calibration-frozen-parity.check \
  candidate-changed-paths.txt candidate-scope.check "$run/capture/CAPTURE.sha256" "$run/writer/CANDIDATE.sha256" > FIT.sha256
sha256sum --strict -c FIT.sha256
