#!/usr/bin/env bash
set -euo pipefail
store=/mnt/plexpool/uor-r4-corpus/runs
prior="$store/20261122-codex-source-finish"
ancestor="$store/20261122-codex-negator-action"
run="$store/20261122-codex-first-role"
audit="$run/audit"
capture="$run/capture"
predecessor="$prior/writer/target/release/direct-retry-writer"
candidate="$run/writer/target/release/direct-retry-writer"
artifact="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$ancestor/audit/token-pieces.json"

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
test -x "$predecessor"
awk -v old="$predecessor" -v artifact="$artifact" '$2==old || $2==artifact' \
  "$prior/audit/dispatch-inputs.sha256" > inherited.sha256
test "$(wc -l < inherited.sha256)" -eq 2
sha256sum --strict -c inherited.sha256 > inherited.check
sha256sum "$pieces" "$prior/capture-combined/manifest.json" "$ancestor/capture/manifest.json" > packet-sources.sha256
sha256sum --strict -c packet-sources.sha256 > packet-sources.check
(cd "$capture" && sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 predecessor.sha256) > capture.check

jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > script-index.json
jq -n --slurpfile scripts script-index.json '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id|
  {id:$id,script:$scripts[0][$id],transcript:.}]' \
  "$capture"/transcripts/*.json > records.json
jq -es 'add' "$prior/capture-combined/manifest.json" "$ancestor/capture/manifest.json" > prior-manifests.json
jq -e --argjson script_count "$(jq length script-index.json)" --slurpfile refs "$capture/reference-final.json" --slurpfile spans "$capture/source-spans.json" \
  --slurpfile records records.json --slurpfile manifest "$capture/manifest.json" \
  --slurpfile annotations "$capture/action-annotations.json" --slurpfile orders "$capture/order-annotations.json" \
  --slurpfile stock "$capture/ordinary-replies.json" --slurpfile prior prior-manifests.json \
  --slurpfile pieces "$pieces" \
  -f packet.jq "$capture/home-writer-input.json" > packet-checked.json
test "${1:-}" != packet-only || exit 0
test -x "$candidate"
(
  cd "$run/writer"
  sha256sum --strict -c CANDIDATE.sha256 inherited-tables.sha256
  (cd calibration && sha256sum --strict -c calibration.sha256 inputs.sha256)
) > candidate.check
cmp "$run/writer/calibration/source-finish.json" "$prior/writer/calibration/source-finish.json" \
  > calibration-frozen-parity.check
cp "$run/writer/changed-paths.txt" candidate-changed-paths.txt
diff -u - candidate-changed-paths.txt <<'PATHS' > candidate-scope.check
source/crates/uor-r4-discrete/src/conjunction.rs
source/crates/uor-r4-discrete/src/instruction_carry.rs
source/crates/uor-r4-discrete/src/instruction_first_role.rs
source/crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
source/crates/uor-r4-discrete/src/third_period.rs
source/docs/labs/question-causal-state/direct-retry/main.rs
PATHS
sha256sum "$predecessor" "$candidate" "$artifact" "$capture/home-writer-input.json" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
