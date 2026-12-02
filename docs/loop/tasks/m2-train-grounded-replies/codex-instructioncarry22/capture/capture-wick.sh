#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?new capture directory}")
cd "$root"
sha256sum -c PRESEAL.sha256 git-novelty.sha256
test "$(cat origin-main-novelty-revision.txt)" = 916d35f46ba6f541c76bfc441d0fa9454a373e2a
./check-supplementary-prior.sh "$root"
./verify-novel-intents.sh "$root"
jq -e -f instruction-lengths.jq intent-novelty-planned.json > instruction-lengths.json
./dispatch-stock.sh "$root"
./finalize-capture.sh "$root" > finalize.log 2>&1
./seal-question.sh "$root" > question.log 2>&1
jq -e -f check-reference-crossing.jq reference-final.json > reference-crossing.json
sha256sum check-reference-crossing.jq reference-crossing.json > REFERENCE-CROSSING.sha256
./seal-stock.sh "$root"
sha256sum STOCK.sha256 home-writer-input.json reference-final.json manifest.json terminal-role-spans.json question-bounds.json user-intent-diff.json \
  capture-wick.sh instruction-lengths.jq instruction-lengths.json > CAPTURE-IDENTITIES.sha256
sha256sum -c CAPTURE-IDENTITIES.sha256 STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 REFERENCE-CROSSING.sha256 > capture-readback.txt
