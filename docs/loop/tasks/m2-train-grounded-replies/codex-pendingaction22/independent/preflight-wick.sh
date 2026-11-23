#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
store=$(dirname "$run")
capture="$run/capture"
audit="$run/audit"
writer="$run/writer"
previous="$store/20261122-codex-job-relation"
old="$previous/writer/target/release/direct-retry-writer"
new="$writer/target/release/direct-retry-writer"
artifact="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
d11=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
stock=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
tokenizer=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
reader=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
awk -v old="$old" -v d11="$artifact" '$2==old || $2==d11' \
  "$previous/audit/dispatch-inputs.sha256" > inherited.sha256
test "$(wc -l < inherited.sha256)" -eq 2
grep -q "^$d11 " inherited.sha256
sha256sum --strict -c inherited.sha256 > inherited.check
sha256sum "$pieces" > token-pieces.sha256
cmp token-pieces.sha256 "$previous/audit/token-pieces.sha256"
(
  cd "$capture"
  test -s CAPTURE.sha256
  sha256sum --strict -c CAPTURE.sha256 frozen-inputs.sha256
  grep -q "^$stock .*\/uor-chat$" frozen-inputs.sha256
  grep -q "^$d11 .*\.d11$" frozen-inputs.sha256
  grep -q "^$tokenizer .*\/tokenizer\.json$" frozen-inputs.sha256
  sha256sum --strict -c BLIND.sha256 STOCK.sha256 prior-manifests.sha256
  for path in blind-seal.utc capture-start.utc capture-end.utc; do test -s "$path"; done
  [[ $(cat blind-seal.utc) == "$(cat capture-start.utc)" || $(cat blind-seal.utc) < $(cat capture-start.utc) ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) ]]
) > capture.check

jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > script-index.json
jq -n --slurpfile scripts script-index.json '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > transport.json
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort -u > stock-id-exits.txt
jq -r '.[].id' transport.json | sort -u > stock-id-transcripts.txt
cmp stock-id-exits.txt stock-id-transcripts.txt
test "$(wc -l < "$capture/exits.txt")" -eq "$(wc -l < stock-id-transcripts.txt)"
jq -se 'length==4 and all(.[]; (.turn_occurrences|length)>0 and
  all(.turn_occurrences[]; .bare==0 and .leading_space==0))' \
  "$capture/train-overlap.json" "$capture/train-opening-overlap.json" \
  "$capture/train-repeat-overlap.json" "$capture/train-value-overlap.json" > training.check
jq -ef packet.jq --slurpfile references "$capture/reference-final.json" \
  --slurpfile spans "$capture/source-spans.json" --slurpfile design "$capture/manifest.json" \
  --slurpfile prior "$capture/prior-rows.json" --slurpfile transport transport.json \
  --slurpfile pieces "$pieces" --arg d11 "$d11" --arg tokenizer "$tokenizer" --arg reader "$reader" \
  "$strict" > packet-checked.json

if [[ ${2:-} == packet-only ]]; then exit 0; fi
test -x "$old"
test -x "$new"
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256) > candidate.check
sha256sum "$old" "$new" "$artifact" "$strict" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
