#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
capture="$root/capture"
writer="$root/writer"
grade="$root/grade"
previous="$store/20261123-codex-scope-job"
prior="$previous/writer/target/release/direct-retry-writer"
current="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
runner="$root/analysis/dispatch-wick.sh"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
prior_hash=5f34f3508d208e72d304c85fc79df9b3c605b2d0673125fb93d974852bb22015
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
tokenizer_hash=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
stock_hash=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
question_hash=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$grade/preflight.XXXXXX")
printf '%s  %s\n' "$prior_hash" "$prior" "$d11_hash" "$d11" "$pieces_hash" "$pieces" > "$stage/inherited.sha256"
sha256sum --strict -c "$stage/inherited.sha256" > "$stage/inherited.check"
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256 source-tree.sha256) > "$stage/candidate.check"
(
  cd "$capture"
  sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 \
    REFERENCES.sha256 ORDINARY.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  grep -q "^$stock_hash .*\/uor-chat$" frozen-inputs.sha256
  grep -q "^$d11_hash .*\.d11$" frozen-inputs.sha256
  grep -q "^$tokenizer_hash .*\/tokenizer\.json$" frozen-inputs.sha256
  grep -Fq "  $previous/capture/manifest.json" prior-manifests.sha256
  test "$(grep -cx true training-novelty.check)" -eq 2
  jq -es 'all(.[]; (.turn_occurrences | length) > 0 and
    all(.turn_occurrences[]; .bare == 0 and .leading_space == 0))' train-overlap.json train-value-overlap.json
  [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) || $(cat capture-start.utc) == "$(cat capture-end.utc)" ]]
  test ! -s verify.stderr
  test ! -s bind-addresses.stderr
) > "$stage/capture.check"

jq -n '[inputs|{key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}]|from_entries' \
  "$capture"/scripts/*.json > "$stage/scripts.json"
jq -n --slurpfile scripts "$stage/scripts.json" '[inputs|
  (input_filename|split("/")|last|rtrimstr(".json")) as $id |
  {id:$id,script:$scripts[0][$id],transcript:.}]' "$capture"/transcripts/*.json > "$stage/transport.json"
awk 'NF!=4 || $2!="exit" || $3!="status:" || $4!="0" {exit 1} {print $1}' "$capture/exits.txt" |
  sort > "$stage/stock-ids.txt"
jq -r '.[].id' "$stage/transport.json" | sort | cmp - "$stage/stock-ids.txt"
test "$(wc -l < "$stage/stock-ids.txt")" -eq 1024
(cd "$capture" && xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt) |
  cmp - "$capture/prior-rows.json"

jq -ef predecessor-packet.jq --arg d11 "$d11_hash" --arg tokenizer "$tokenizer_hash" --arg reader "$question_hash" \
  --slurpfile manifest "$capture/manifest.json" --slurpfile refs "$capture/reference-with-history.json" \
  --slurpfile spans "$capture/source-spans.json" --slurpfile actions "$capture/action-annotations.json" \
  --slurpfile stock "$capture/ordinary-replies.json" --slurpfile prompt_only "$capture/writer-input.json" \
  --slurpfile transport "$stage/transport.json" --slurpfile records "$capture/records.jsonl" \
  --slurpfile prior "$capture/prior-rows.json" --slurpfile pieces "$pieces" \
  "$capture/home-writer-input.json" > "$stage/packet.json"
jq -ef addresses.jq --argjson validate true --slurpfile pieces "$pieces" --slurpfile strict "$capture/writer-input.json" \
  --slurpfile correct "$capture/pending-addresses.jsonl" --slurpfile neutral "$capture/neutral-addresses.jsonl" \
  "$stage/packet.json" > "$stage/addressed.json"
jq -e --slurpfile refs "$capture/reference-final.json" --slurpfile proof "$capture/clause-address-proof.json" '
  (.cases | INDEX(.id)) as $cases |
  def same_span($actual;$derived):
    $actual.text == $derived.text and $actual.token_range == [$derived.start,$derived.end]
    and $actual.period_at == $derived.end and $actual.previous_period == $derived.section_start-1
    and $actual.ids == $derived.token_ids and
    ($actual.byte_range | map(.+1)) == [$derived.receipt.byte_start,$derived.receipt.byte_end];
  ($refs[0]|length)==($cases|length) and ($proof[0]|map(.id)|sort)==($cases|keys)
  and all($refs[0][]; .gold==$cases[.id].gold and .owed==$cases[.id].owed
    and .order==$cases[.id].order and .terminal_action==$cases[.id].terminal_action)
  and all($proof[0][];
    $cases[.id].address as $span | same_span(.pending;$span.correct) and same_span(.neutral;$span.neutral))
' "$stage/addressed.json" > "$stage/annotation-parity.check"
jq -e 'del(.cases) | select(.count == 1024 and .cells == 64 and .factor_blocks == 256
  and .pairs == {repeat:512,scope:512,job:512,location:512})' "$stage/addressed.json" > "$stage/packet-summary.json"

for file in inherited.sha256 inherited.check candidate.check capture.check stock-ids.txt \
    addressed.json annotation-parity.check packet-summary.json; do
  test ! -e "$grade/$file"
  cp "$stage/$file" "$grade/$file"
done
sha256sum "$prior" "$current" "$d11" "$capture/home-writer-input.json" \
  "$capture/pending-addresses.jsonl" "$capture/neutral-addresses.jsonl" "$runner" > dispatch-inputs.sha256
sha256sum --strict -c dispatch-inputs.sha256 > dispatch-inputs.check
