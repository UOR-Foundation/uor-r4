#!/usr/bin/env bash
set -euo pipefail
cd "${1:?provide Wick capture directory}"
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
sha256sum -c frozen-inputs.sha256 > /dev/null
sha256sum -c GRADING-INPUTS.sha256 > /dev/null
sha256sum -c CAPTURE.sha256 > /dev/null
read -r you live period < <(jq -er '.model.vocab | [.["ĠYou"], .["Ġlive"], .["."]]
  | if all(.[]; type == "number") then @tsv else error("missing tokenizer IDs") end' "$tokenizer")
jq -e --slurpfile openers expected-first-assistant-openers.json \
  --slurpfile homes home-source-spans.json --slurpfile writer home-writer-input.json \
  --argjson you "$you" --argjson live "$live" --argjson period "$period" \
  -f verify-provenance.jq manifest.json > provenance-check.json
sha256sum GRADING-INPUTS.sha256 check-provenance.sh verify-provenance.jq provenance-check.json > PROVENANCE.sha256
sha256sum -c PROVENANCE.sha256
