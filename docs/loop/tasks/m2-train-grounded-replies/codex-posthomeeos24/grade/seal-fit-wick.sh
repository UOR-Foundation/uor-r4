#!/usr/bin/env bash
# Run only after the independent reviewer accepts the capture and writer seals.
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
r=$(dirname "$g")
runs=$(dirname "$r")
w="$r/writer"
c="$r/capture/v2"
p="$c/primary"
prior="$runs/20261124-codex-stmtrelease"
fb="$runs/20261124-codex-factbind"
cd "$g"
test ! -e FIT.sha256
test ! -e FIT.utc
test ! -e dispatch-inputs.sha256
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executable.sha256 changed-source.sha256 predecessor.sha256)
(cd "$w/finite" && sha256sum --quiet --strict -c finite.sha256 inputs.sha256)
(cd "$prior/release" && sha256sum --quiet --strict -c CANDIDATE.sha256 executables.sha256)
(cd "$c" && sha256sum --quiet --strict -c DESIGN.sha256 frozen-inputs.sha256 script-files.sha256)
(cd "$p" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256 raw.sha256)
(cd "$c/replay-stock" && sha256sum --quiet --strict -c "$p/packets.sha256" "$p/raw.sha256")
(cd finite && sha256sum --quiet --strict -c FINITE.sha256)
(cd capture-audit && sha256sum --quiet --strict -c CAPTURE-AUDIT.sha256)
(cd candidate-audit && sha256sum --quiet --strict -c CANDIDATE-AUDIT.sha256 runtime.sha256)
(cd pipeline-audit && sha256sum --quiet --strict -c PIPELINE-AUDIT.sha256)
jq -e 'length==16' finite/calibrations.json >/dev/null
jq -e '.pairs==32 and .rows==64 and .reached==64' capture-audit/references.json >/dev/null
jq -e '.matched_native_predecessor and .matched_pending_job and .stop_returned.exact and (.native_returned.exact|not)' \
  candidate-audit/candidate-calibration.json >/dev/null
test "$(cat pipeline-audit/pipeline.check)" = true
date -u +%FT%T.%9NZ > FIT.utc
fit_at=$(date -d "$(cat FIT.utc)" +%s)
for timestamp in "$c/design-seal.utc" "$p/capture-end.utc" "$w/CANDIDATE.utc"; do
  test "$(date -d "$(cat "$timestamp")" +%s)" -le "$fit_at"
done
readarray -t fixed < <(awk '{print $2}' "$prior/capture/frozen-inputs.sha256")
sha256sum "$r/analysis/dispatch-wick.sh" \
  "${fixed[@]}" "$prior/capture/frozen-inputs.sha256" "$prior/release/CANDIDATE.sha256" \
  "$prior/release/target/release/statement-release" "$prior/release/donors.json" \
  "$fb/reader/bin/native-fact-reader" "$w/CANDIDATE.sha256" "$w/CANDIDATE.utc" \
  "$w/target/release/statement-release" "$w/finite/finite.sha256" \
  "$c/DESIGN.sha256" "$c/frozen-inputs.sha256" "$c/script-files.sha256" "$c/design-seal.utc" \
  "$p/CAPTURE.sha256" "$p/raw.sha256" "$p/packets.sha256" "$p/novelty.json" \
  "$c/replay-stock/stock-replay.check" "$p/"{reference,blind,roles,spans,ctrl-spans,copy,first-home,pending,pending-swapped}.json \
  "$c/calibration/"{calibration.sha256,summary.json} > dispatch-inputs.sha256
sha256sum FIT.md FIT.utc registration.md dispatch-inputs.sha256 \
  ./*.jq ./*.sh finite/{FINITE.sha256,vocab.json,calibrations.json} \
  capture-audit/{CAPTURE-AUDIT.sha256,references.json} \
  candidate-audit/{CANDIDATE-AUDIT.sha256,candidate-calibration.json,runtime.sha256} \
  pipeline-audit/{PIPELINE-AUDIT.sha256,pipeline.check} > FIT.sha256
sha256sum --quiet --strict -c FIT.sha256 dispatch-inputs.sha256
chmod a-w FIT.md FIT.utc FIT.sha256 dispatch-inputs.sha256 *.jq *.sh registration.md
sha256sum FIT.sha256
