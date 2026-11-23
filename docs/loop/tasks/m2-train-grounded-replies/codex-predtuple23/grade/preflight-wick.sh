#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
capture="$root/capture"
writer="$root/writer"
grade="$root/grade"
previous="$store/20261123-codex-scope-gate"
prior="$previous/writer/target/release/direct-retry-writer"
current="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
runner="$root/analysis/dispatch-wick.sh"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
prior_hash=4b9aa0780c3b8b5f66308b5246c7f805a819df43c1876a3c299095d6ff94c4f1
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
(
  cd "$capture"
  sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
    frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  test -s capture-start.utc
  test -s capture-end.utc
  test -s blind-seal.utc
  [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
  [[ $(cat capture-start.utc) < $(cat capture-end.utc) ]]
  grep -F "$stock_hash" frozen-inputs.sha256
  grep -F "$d11_hash" frozen-inputs.sha256
  grep -F "$tokenizer_hash" frozen-inputs.sha256
  test "$(grep -cx true training-novelty.check)" -eq 3
  test ! -s verify.stderr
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
  --slurpfile pieces "$pieces" -f packet.jq "$capture/home-writer-input.json" > "$stage/packet.json"
jq -e '
  .cases as $cases |
  select(.rows==688 and ($cases|group_by(.block_id)|length)==8
    and (($cases|group_by(.condition)|map({key:.[0].condition,value:length})|from_entries)==
      {bound:576,unbound:32,malformed:16,unsupported:16,other_referent:16,absent:16,conflict:16})
    and ($cases|map(select(.condition=="bound"))|group_by([.carrier,.expected_tuple,.requested_action,.placement])|
      length==72 and all(.[];length==8)))
  | del(.cases)
' "$stage/packet.json" > "$stage/packet-summary.json"
(
  cd "$writer"
  sha256sum --strict -c CANDIDATE.sha256
  grep -Fx "$(sha256sum target/release/direct-retry-writer)" CANDIDATE.sha256
) > "$stage/candidate.check"
sha256sum "$prior" "$current" "$d11" "$capture/home-writer-input.json" "$runner" > "$stage/dispatch-inputs.sha256"
sha256sum --strict -c "$stage/dispatch-inputs.sha256" > "$stage/dispatch-inputs.check"
for file in inherited.sha256 inherited.check candidate.check capture.check packet.json packet-summary.json stock-ids.txt \
    dispatch-inputs.sha256 dispatch-inputs.check; do
  test ! -e "$grade/$file"
  cp "$stage/$file" "$grade/$file"
done
