#!/usr/bin/env bash
set -euo pipefail

store=/mnt/plexpool/uor-r4-corpus/runs
prior="$store/20261122-codex-negator-action"
run="$store/20261122-codex-source-finish"
audit="$run/audit"

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
(cd "$run/writer" && sha256sum --strict -c inherited-tables.sha256) > inherited-tables.check
(cd "$run/writer/calibration" && sha256sum --strict -c calibration.sha256) > calibration.check
cmp "$run/writer/calibration/bound-negator.json" "$prior/writer/calibration/bound-negator.json" \
  > calibration-frozen-parity.check
jq -e '.rows==640 and .order_pairs==320 and .contrast_pairs==160 and
  (.crossed_copy_families|map(.pairs)|add)==80' packet-checked.json > census.check
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-final.check
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.md ORDER.md FIT-protocol.md FIT.utc dispatch-inputs.sha256 dispatch-inputs.check \
  dispatch-final.check packet.jq preflight-wick.sh score.jq summary.jq readback-wick.sh seal-wick.sh \
  packet-checked.json census.check records.json script-index.json capture.check candidate.check \
  inherited.sha256 inherited.check inherited-tables.check calibration.check calibration-frozen-parity.check \
  capture-raw.check capture-anchored-raw.check "$run/capture-combined/CAPTURE.sha256" \
  "$run/writer/CANDIDATE.sha256" > FIT.sha256
sha256sum --strict -c FIT.sha256
