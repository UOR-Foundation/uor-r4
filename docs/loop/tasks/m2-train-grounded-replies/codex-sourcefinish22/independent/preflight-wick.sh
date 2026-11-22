#!/usr/bin/env bash
set -euo pipefail

store=/mnt/plexpool/uor-r4-corpus/runs
prior="$store/20261122-codex-negator-action"
run="$store/20261122-codex-source-finish"
artifact="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
audit="$run/audit"
capture="$run/capture-combined"
predecessor="$prior/writer/target/release/direct-retry-writer"
candidate="$run/writer/target/release/direct-retry-writer"

test ! -e "$run/results"
test ! -e "$audit/FIT.sha256"
test -x "$predecessor"
test -x "$candidate"

# Compare both inherited paths to the already retained dispatch receipt.
awk -v old="$predecessor" -v d11="$artifact" '$2==old || $2==d11' \
  "$prior/audit/dispatch-inputs.sha256" > "$audit/inherited.sha256"
test "$(wc -l < "$audit/inherited.sha256")" -eq 2
sha256sum --strict -c "$audit/inherited.sha256" > "$audit/inherited.check"
(cd "$run/writer" && sha256sum --strict -c CANDIDATE.sha256) > "$audit/candidate.check"
(cd "$capture" && sha256sum --strict -c CAPTURE.sha256) > "$audit/capture.check"

source_runs=("$run/capture" "$run/capture-anchored")
for source in "${source_runs[@]}"; do
  (cd "$source" && sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256) \
    > "$audit/$(basename "$source")-raw.check"
done
jq -n '[inputs | {key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}] | from_entries' \
  "${source_runs[0]}"/scripts/*.json "${source_runs[1]}"/scripts/*.json > "$audit/script-index.json"
jq -n --slurpfile scripts "$audit/script-index.json" '[inputs |
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' \
  "${source_runs[0]}"/transcripts/*.json "${source_runs[1]}"/transcripts/*.json > "$audit/records.json"

jq -e --slurpfile refs "$capture/reference-final.json" \
  --slurpfile spans "$capture/source-spans.json" \
  --slurpfile records "$audit/records.json" \
  --slurpfile manifest "$capture/manifest.json" \
  --slurpfile annotations "$capture/action-annotations.json" \
  --slurpfile prior "$prior/capture/manifest.json" \
  --slurpfile pieces "$prior/audit/token-pieces.json" \
  -f "$audit/packet.jq" "$capture/home-writer-input.json" > "$audit/packet-checked.json"

sha256sum "$predecessor" "$candidate" "$artifact" "$capture/home-writer-input.json" > "$audit/dispatch-inputs.sha256"
sha256sum --strict -c "$audit/dispatch-inputs.sha256" > "$audit/dispatch-inputs.check"
