#!/usr/bin/env bash
set -euo pipefail
run=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-handoff
cd "$run/audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test "$(wc -l < dispatch-inputs.sha256)" -eq 4
sha256sum --strict -c dispatch-inputs.sha256 packet-sources.sha256 inherited.sha256 >/dev/null
test "$(wc -l < capture.check)" -eq 1122
jq -e '.rows==320 and .pairs==160 and .same_token_wrong_address==320' packet-checked.json >/dev/null
date -u +%FT%T.%NZ > FIT.utc
files=(ORDER.md FIT.md FIT-protocol.md FIT.utc packet.jq score.jq summary.jq compare.jq compare-primary.jq
  preflight-wick.sh seal-wick.sh readback-wick.sh dispatch-inputs.sha256 dispatch-inputs.check
  inherited.sha256 inherited.check candidate.check capture.check packet-sources.sha256 packet-sources.check
  writer-source-review.check calibration-frozen-parity.check packet-checked.json prior-rows.check training.check
  old-audit-summary.json historical/SHA256SUMS)
sha256sum "${files[@]}" > FIT.sha256
sha256sum --strict -c FIT.sha256
chmod a-w FIT.sha256 dispatch-inputs.sha256 FIT.md
