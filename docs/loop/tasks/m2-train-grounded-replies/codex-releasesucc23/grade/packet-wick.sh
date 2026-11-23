#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
capture="$root/capture"
previous="$store/20261123-codex-uniqueoperands"
prior="$previous/writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
prior_hash=eb54ae580d6670d64d8c7d6cd7ee8862084d007384c675f84c6410f632c6dc41
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
tokenizer_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
stock_hash=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
question_hash=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
printf '%s  %s\n' "$prior_hash" "$prior" "$d11_hash" "$d11" "$pieces_hash" "$pieces" > "$stage/inherited.sha256"
sha256sum --strict -c "$stage/inherited.sha256" > "$stage/inherited.check"
(
  cd "$capture"
  sha256sum --strict --quiet -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
    frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256 PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256 RELEASE-SOURCES.sha256
  [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) ]]
  grep -F "$stock_hash" frozen-inputs.sha256
  grep -F "$d11_hash" frozen-inputs.sha256
  grep -F "$tokenizer_hash" frozen-inputs.sha256
  test "$(grep -cx true training-novelty.check)" -eq 3
  test ! -s verify.stderr
  printf '%s\n' 'Capture manifests, chronology, and novelty verified.'
) > "$stage/capture.check"
jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > "$stage/scripts.json"
jq -n --slurpfile scripts "$stage/scripts.json" '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > "$stage/transport.json"
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort > "$stage/stock-ids.txt"
jq -r '.[].id' "$stage/transport.json" | sort | cmp - "$stage/stock-ids.txt"

jq -e -L . --arg d11 "$d11_hash" --arg tokenizer "$tokenizer_hash" --arg reader "$question_hash" \
  --slurpfile refs "$capture/reference-with-history.json" --slurpfile spans "$capture/source-spans.json" \
  --slurpfile conditions "$capture/conditions.json" --slurpfile transport "$stage/transport.json" \
  --slurpfile pieces "$pieces" -f packet.jq "$capture/home-writer-input.json" > "$stage/base-packet.json"
addresses=(jq -e --slurpfile pieces "$pieces" --slurpfile correct "$capture/correct-addresses.jsonl")
"${addresses[@]}" --slurpfile wrong "$capture/wrong-addresses.jsonl" \
  -f addresses.jq "$stage/base-packet.json" > "$stage/operand-packet.json"
jq -e --slurpfile source "$capture/release-sources.jsonl" -f packet-source.jq "$stage/operand-packet.json" > "$stage/packet.json"
if "${addresses[@]}" --slurpfile wrong "$capture/correct-addresses.jsonl" \
  -f addresses.jq "$stage/base-packet.json" > "$stage/bad-sidecar.json" 2> "$stage/bad-sidecar.stderr"; then
  echo 'Accepted the authentic operand address falsely supplied as its same-literal foil' >&2
  exit 1
fi
grep -F 'correct or wrong supplied slot is not physically verified' "$stage/bad-sidecar.stderr" > "$stage/packet-corruption.check"
jq -e -f packet-census.jq "$stage/packet.json" > "$stage/packet-summary.json"
for file in inherited.sha256 inherited.check capture.check packet.json packet-summary.json stock-ids.txt packet-corruption.check; do
  test ! -e "$file"
  cp "$stage/$file" "$file"
done
