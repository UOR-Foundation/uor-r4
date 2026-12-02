#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick run root required}")
store=$(dirname "$run")
capture="$run/capture"
audit="$run/audit"
writer="$run/writer"
prior="$store/20261122-codex-restate-pending"
old="$prior/writer/target/release/direct-retry-writer"
new="$writer/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
strict="$capture/home-writer-input.json"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
prior_writer_digest=6b610ecf09b0406017540e0838dc6f06987defe786fd3259591ad03520ecf066
d11_digest=2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
pieces_digest=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
stock_digest=be730ac3779322c8b8f29177b0eff5c8a7b6bcbaae6db8ab8cc4dfbb9271cef7
tokenizer_digest=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
reader_digest=9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b

cd "$audit"
test ! -e FIT.sha256
test ! -e "$run/results"

if [[ ${2:-} == capture || ${2:-} == "" ]]; then
  (
    cd "$capture"
    sha256sum --strict -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
    grep -q "^$stock_digest .*\/uor-chat$" frozen-inputs.sha256
    grep -q "^$d11_digest .*\.d11$" frozen-inputs.sha256
    grep -q "^$tokenizer_digest .*\/tokenizer\.json$" frozen-inputs.sha256
    grep -Fx "1e70681920c21f13d40a013a161354db08ebf5300832afc79e87c16d394375c5  $prior/capture/manifest.json" prior-manifests.sha256
    [[ $(cat blind-seal.utc) < $(cat capture-start.utc) || $(cat blind-seal.utc) == "$(cat capture-start.utc)" ]]
    [[ $(cat capture-start.utc) < $(cat capture-end.utc) || $(cat capture-start.utc) == "$(cat capture-end.utc)" ]]
  ) > capture.check
  printf '%s  %s\n' "$pieces_digest" "$pieces" | sha256sum --strict -c - > pieces.check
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
  (cd "$capture" && xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt) |
    cmp - "$capture/prior-rows.json"
  jq -ef packet.jq --slurpfile refs "$capture/reference-with-history.json" \
    --slurpfile spans "$capture/source-spans.json" --slurpfile manifest "$capture/manifest.json" \
    --slurpfile stock "$capture/ordinary-replies.json" --slurpfile base_input "$capture/writer-input.json" \
    --slurpfile records "$capture/records.jsonl" --slurpfile prior "$capture/prior-rows.json" \
    --slurpfile transport transport.json --slurpfile pieces "$pieces" \
    --arg d11 "$d11_digest" --arg tokenizer "$tokenizer_digest" --arg reader "$reader_digest" \
    "$strict" > packet-checked.json
  jq -nef training.jq --slurpfile manifest "$capture/manifest.json" \
    --slurpfile turns "$capture/train-overlap.json" \
    --slurpfile values "$capture/train-value-overlap.json" \
    --slurpfile held "$capture/train-held-overlap.json" > training.check
fi

if [[ ${2:-} == writer || ${2:-} == "" ]]; then
  test -x "$old"
  test -x "$new"
  printf '%s  %s\n' "$prior_writer_digest" "$old" "$d11_digest" "$d11" "$pieces_digest" "$pieces" > inherited.sha256
  sha256sum --strict -c inherited.sha256 > inherited.check
  (cd "$writer" && sha256sum --strict -c CANDIDATE.sha256) > candidate.check
  (cd "$writer" && sha256sum --strict -c source-tree.sha256) > candidate-source.check
  (cd "$writer/calibration" && sha256sum --strict -c inputs.sha256 calibration.sha256) > calibration.check
  for mode in slot-bind pending-force-true pending-force-false; do
    cmp "$prior/results/$mode.json" "$writer/calibration/$mode.json"
  done
  (
    cd "$audit"
    mkdir -p calibration
    for mode in slot-bind pending-reader pending-force-true pending-force-false; do
      jq -ecf score.jq --arg mode "$mode" --slurpfile packet "$prior/audit/packet-checked.json" \
        --slurpfile pieces "$pieces" "$writer/calibration/$mode.json" > "calibration/$mode.json"
    done
    jq -escf combine.jq --slurpfile packet "$prior/audit/packet-checked.json" \
      calibration/{slot-bind,pending-reader,pending-force-true,pending-force-false}.json > calibration/joined.json
    jq -ef summary.jq calibration/joined.json > calibration/summary.json
    sha256sum calibration/*.json > calibration-audit.sha256
  )
fi
