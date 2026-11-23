#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
store=$(dirname "$run")
capture="$run/capture"
audit="$run/audit"
writer="$run/writer"
previous="$store/20261122-codex-pending-action"
old="$previous/writer/target/release/direct-retry-writer"
new="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
d11_digest=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
stock_digest=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
tokenizer_digest=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
reader_digest=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
(
  awk -v old="$old" -v artifact="$d11" '$2==old || $2==artifact' "$previous/audit/dispatch-inputs.sha256"
  cat "$previous/audit/token-pieces.sha256"
) > inherited.sha256
test "$(wc -l < inherited.sha256)" -eq 3
grep -q "^$d11_digest " inherited.sha256
sha256sum --strict -c inherited.sha256 > inherited.check
(
  cd "$capture"
  sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  grep -q "^$stock_digest .*\/uor-chat$" frozen-inputs.sha256
  grep -q "^$d11_digest .*\.d11$" frozen-inputs.sha256
  grep -q "^$tokenizer_digest .*\/tokenizer\.json$" frozen-inputs.sha256
  [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) ]]
) > capture.check

jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > script-index.json
jq -n --slurpfile scripts script-index.json '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > transport.json
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort > stock-id-exits.txt
jq -r '.[].id' transport.json | sort > stock-id-transcripts.txt
cmp stock-id-exits.txt stock-id-transcripts.txt
test "$(wc -l < stock-id-exits.txt)" -eq 512
jq -se 'length==3 and all(.[]; (.turn_occurrences|length)>0 and
  all(.turn_occurrences[]; .bare==0 and .leading_space==0))' \
  "$capture/train-overlap.json" "$capture/train-opening-overlap.json" \
  "$capture/train-value-overlap.json" > training.check
jq -ef packet.jq --slurpfile references "$capture/reference-final.json" \
  --slurpfile spans "$capture/source-spans.json" --slurpfile design "$capture/manifest.json" \
  --slurpfile orders "$capture/order-annotations.json" --slurpfile actions "$capture/action-annotations.json" \
  --slurpfile records "$capture/records.jsonl" --slurpfile prior "$capture/prior-rows.json" \
  --slurpfile transport transport.json --slurpfile pieces "$pieces" \
  --arg d11 "$d11_digest" --arg tokenizer "$tokenizer_digest" --arg reader "$reader_digest" \
  "$strict" > packet-checked.json
if [[ ${2:-} == packet-only ]]; then exit 0; fi

test -x "$old"
test -x "$new"
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256) > candidate.check
sha256sum "$old" "$new" "$d11" "$strict" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
