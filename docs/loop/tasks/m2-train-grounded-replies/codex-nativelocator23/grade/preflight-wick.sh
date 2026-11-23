#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run directory}")
store=$(dirname "$root")
capture="$root/capture"
writer="$root/writer"
grade="$root/grade"
previous="$store/20261123-codex-clause-span"
prior="$previous/writer/target/release/direct-retry-writer"
current="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
runner="$root/analysis/dispatch-wick.sh"
d11_hash=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
prior_hash=068d2fe4139047678f1250fabac7a80d43a368cfbcd47ec9077dd5390ff0d1ab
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
(cd "$writer" && sha256sum --strict -c CANDIDATE.sha256 source-tree.sha256 predecessor.sha256) > "$stage/candidate.check"
(
  cd "$writer/calibration"
  sha256sum --strict --quiet -c calibration.sha256 inputs.sha256
  test "$(cat content-replay.check)" = true
  test ! -s content-address.stdout
  grep -F 'pending clause spans require pending-scope-job' content-address.stderr
) > "$stage/content-input.check"
(
  cd "$capture"
  sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 \
    REFERENCES.sha256 ORDINARY.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
  grep -q "^$stock_hash .*/uor-chat$" frozen-inputs.sha256
  grep -q "^$d11_hash .*\.d11$" frozen-inputs.sha256
  grep -q "^$tokenizer_hash .*/tokenizer\.json$" frozen-inputs.sha256
  grep -Fq "  $previous/capture/manifest.json" prior-manifests.sha256
  test "$(grep -cx true training-novelty.check)" -eq 2
  jq -es 'all(.[]; (.turn_occurrences|length)>0 and all(.turn_occurrences[]; .bare==0 and .leading_space==0))' \
    train-overlap.json train-value-overlap.json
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
(cd "$capture" && xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt) |
  cmp - "$capture/prior-rows.json"

jq -ef packet.jq --arg d11 "$d11_hash" --arg tokenizer "$tokenizer_hash" --arg reader "$question_hash" \
  --slurpfile manifest "$capture/manifest.json" --slurpfile refs "$capture/reference-with-history.json" \
  --slurpfile final "$capture/reference-final.json" --slurpfile spans "$capture/source-spans.json" \
  --slurpfile conditions "$capture/conditions.json" --slurpfile stock "$capture/ordinary-replies.json" \
  --slurpfile prompt_only "$capture/writer-input.json" --slurpfile transport "$stage/transport.json" \
  --slurpfile prior "$capture/prior-rows.json" --slurpfile pieces "$pieces" \
  --slurpfile first_addresses "$capture/first-addresses.jsonl" --slurpfile second_addresses "$capture/second-addresses.jsonl" \
  --slurpfile command_addresses "$capture/primary-addresses.jsonl" --slurpfile other_addresses "$capture/other-addresses.jsonl" \
  "$capture/home-writer-input.json" > "$stage/packet.json"
jq -e 'del(.cases) | select(.counts==[
  {condition:"conflict",position:"early",rows:64},{condition:"conflict",position:"late",rows:64},
  {condition:"determinate",position:"early",rows:512},{condition:"determinate",position:"late",rows:512}]
  and .rows==1152 and .pairs==576)' "$stage/packet.json" > "$stage/packet-summary.json"
jq -e --slurpfile rows "$stage/packet.json" '
  ($rows[0].cases | INDEX(.id)) as $ids |
  (map(.id)|sort)==($ids|keys) and all(.[];
    ($ids[.id] as $row | .job_entry_start==$row.bounds.job[0] and .home_entry_start==$row.bounds.home[0]))
' "$capture/source-spans.json" > "$stage/annotation-parity.check"

sha256sum "$prior" "$current" "$d11" "$capture/home-writer-input.json" \
  "$capture/primary-addresses.jsonl" "$capture/other-addresses.jsonl" "$runner" > "$stage/dispatch-inputs.sha256"
sha256sum --strict -c "$stage/dispatch-inputs.sha256" > "$stage/dispatch-inputs.check"
for file in inherited.sha256 inherited.check candidate.check content-input.check capture.check stock-ids.txt packet.json packet-summary.json \
    annotation-parity.check dispatch-inputs.sha256 dispatch-inputs.check; do
  test ! -e "$grade/$file"
  cp "$stage/$file" "$grade/$file"
done
