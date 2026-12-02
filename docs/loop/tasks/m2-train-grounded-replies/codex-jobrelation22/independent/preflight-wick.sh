#!/usr/bin/env bash
set -euo pipefail

run=${1:?Wick run root required}
store=$(dirname "$run")
previous="$store/20261122-codex-role-handoff"
capture="$run/capture"
audit="$run/audit"
writer="$run/writer"
old="$previous/writer/target/release/direct-retry-writer"
new="$writer/target/release/direct-retry-writer"
artifact="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
awk -v old="$old" -v d11="$artifact" '$2==old || $2==d11' \
  "$previous/audit/dispatch-inputs.sha256" > inherited.sha256
test "$(wc -l < inherited.sha256)" -eq 2
sha256sum --strict -c inherited.sha256 > inherited.check
sha256sum "$pieces" > token-pieces.sha256
(
  cd "$capture"
  shopt -s nullglob
  seals=(*.sha256)
  test "${#seals[@]}" -ge 3
  sha256sum --strict -c "${seals[@]}"
) > capture.check
jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > script-index.json
jq -n --slurpfile scripts script-index.json '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > transport.json
jq -se 'length>=3 and all(.[]; (.turn_occurrences|length)>0 and
  all(.turn_occurrences[]; .bare==0 and .leading_space==0))' \
  "$capture/train-overlap.json" "$capture/train-opening-overlap.json" "$capture/train-value-overlap.json" > training.check
jq -ef packet.jq --slurpfile references "$capture/reference-final.json" \
  --slurpfile spans "$capture/source-spans.json" --slurpfile manifest "$capture/manifest.json" \
  --slurpfile relation_spans "$capture/relation-spans.json" \
  --slurpfile prior "$capture/prior-rows.json" --slurpfile transport transport.json \
  --slurpfile pieces "$pieces" "$strict" > packet-checked.json

if [[ ${2:-} == packet-only ]]; then exit 0; fi
test -x "$old"
test -x "$new"
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256) > candidate.check
sha256sum "$old" "$new" "$artifact" "$strict" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
