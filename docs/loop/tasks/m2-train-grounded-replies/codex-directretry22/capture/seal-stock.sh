#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
mkdir -p audit
sha256sum -c SUPPLEMENTARY.sha256 > supplementary-seal.check
./verify-capture.sh "$PWD" "$PWD/audit" > stock-verify.log
jq -es --slurpfile declarations source-spans.json --slurpfile packet home-writer-input.json \
  -f review-declaration-rival.jq records.jsonl > audit/declaration-rivals.json
jq '{rows:length,token_ids:(map(.declaration_is_token)|unique)}' \
  audit/declaration-rivals.json > audit/declaration-rivals-summary.json
jq -e '.pairs|length==128 and all(.[]; .reached==2)' reachability.json > audit/two-turn-pairs.check
jq -e '.first_stop_counts==[{stop:"eos",rows:256}]' audit/physical-spans-summary.json > audit/first-eos.check
jq -e '.second_stop_counts==[{stop:"eos",rows:256}]' audit/physical-spans-summary.json > audit/second-eos.check
jq -e --slurpfile packet home-writer-input.json --slurpfile gold reference-final.json \
  --slurpfile labels manifest.json -f review-stock-coverage.jq terminal-role-spans.json > audit/stock-coverage.json
sha256sum PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 git-novelty.sha256 SUPPLEMENTARY.sha256 predispatch-check.txt supplementary-predispatch-check.txt \
  seal-stock.sh verify-capture.sh review-physical-spans.jq review-declaration-rival.jq review-stock-coverage.jq \
  stock-verify.log audit/{stock-coverage.json,physical-spans.json,physical-spans-summary.json,gold-cap-summary.json,declaration-rivals.json,declaration-rivals-summary.json,two-turn-pairs.check,first-eos.check,second-eos.check} > STOCK.sha256
sha256sum -c STOCK.sha256 > stock-seal-check.txt
