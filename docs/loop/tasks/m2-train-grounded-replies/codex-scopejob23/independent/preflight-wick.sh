#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?diagnostic run root required}")
store=$(dirname "$run")
capture="$run/capture"
writer="$run/writer"
prior="$store/20261122-codex-pending-reader"
audit="$run/audit"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
old="$prior/writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
tokens_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
prior_hash=fb3c6316ded5f22ebbae4e3826dfbbfd10619b964a183cc80e901bf302ff8816
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
stock_hash=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
question_hash=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b
cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"
printf '%s  %s\n' "$prior_hash" "$old" "$d11_hash" "$d11" "$pieces_hash" "$pieces" > inherited.sha256
sha256sum --strict -c inherited.sha256 > inherited.check
(
  cd "$capture"
  sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 \
    REFERENCES.sha256 ORDINARY.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  grep -q "^$stock_hash .*\/uor-chat$" frozen-inputs.sha256
  grep -q "^$d11_hash .*\.d11$" frozen-inputs.sha256
  grep -q "^$tokens_hash .*\/tokenizer\.json$" frozen-inputs.sha256
  grep -Fx "1f6e97c308311653d85c8c232b3eafa67d15e1e930792e7fac39580e15b029e0  $prior/capture/manifest.json" prior-manifests.sha256
  test "$(grep -cx true training-novelty.check)" = 4
  for query in train-overlap.json train-value-overlap.json train-held-overlap.json train-constituent-overlap.json; do
    jq -e --arg query "$query" '
      {query:$query,distinct:(.turn_occurrences|length),
       hits:[.turn_occurrences|to_entries[]|select(.value.bare!=0 or .value.leading_space!=0)]}
      | select(.distinct>0 and (.hits|length)==0)' "$query"
  done
  [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) || $(cat capture-start.utc) == "$(cat capture-end.utc)" ]]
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
test "$(wc -l < stock-id-exits.txt)" -eq 1024
(cd "$capture" && xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt) |
  cmp - "$capture/prior-rows.json"
jq -ef packet.jq --arg d11 "$d11_hash" --arg tokenizer "$tokens_hash" --arg reader "$question_hash" \
  --slurpfile manifest "$capture/manifest.json" --slurpfile refs "$capture/reference-with-history.json" \
  --slurpfile spans "$capture/source-spans.json" --slurpfile actions "$capture/action-annotations.json" \
  --slurpfile stock "$capture/ordinary-replies.json" --slurpfile prompt_only "$capture/writer-input.json" \
  --slurpfile transport transport.json --slurpfile records "$capture/records.jsonl" \
  --slurpfile prior "$capture/prior-rows.json" --slurpfile pieces "$pieces" \
  "$capture/home-writer-input.json" > packet-checked.json
jq -e --slurpfile refs "$capture/reference-final.json" \
  '(.cases | INDEX(.id)) as $cases |
   ($refs[0]|length)==($cases|length) and all($refs[0][];
   .gold==$cases[.id].gold and .owed==$cases[.id].owed and .order==$cases[.id].order
   and .terminal_action==$cases[.id].terminal_action)' packet-checked.json > independent-reference.check
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256) > candidate.check
(cd "$writer" && sha256sum --strict -c source-tree.sha256) > candidate-source.check
(cd "$writer/calibration" && sha256sum --strict -c inputs.sha256 calibration.sha256) > historical-calibration.check
for mode in slot-bind pending-reader pending-force-true pending-force-false; do
  cmp "$prior/results/$mode.json" "$writer/calibration/$mode.json"
done
mkdir -p historical
modes=(pending-reader pending-scope pending-job-ref pending-scope-job pending-force-true pending-force-false slot-bind)
files=()
for mode in "${modes[@]}"; do
  files+=("historical/$mode.json")
  jq -ecf score.jq --arg mode "$mode" --slurpfile packet "$prior/audit/packet-checked.json" \
    --slurpfile pieces "$pieces" "$writer/calibration/$mode.json" > "historical/$mode.json"
done
jq -escf combine.jq --slurpfile packet "$prior/audit/packet-checked.json" "${files[@]}" > historical/joined.json
jq -e '
 ["baseline","scope","job","both"] as $arms |
 [$arms[] as $arm | {arm:$arm, n:length,
  recognized:[.[]|select(.arms[$arm][-1].selected==.owed)]|length,
  wrong_bits:[.[]|select(.arms[$arm][-1].selected!=null and .arms[$arm][-1].selected!=.owed)]|length }]
 | select((map(.recognized)==[256,256,288,512]) and all(.[]; .wrong_bits==0 and .n==512))
' historical/joined.json > historical/readback.json
