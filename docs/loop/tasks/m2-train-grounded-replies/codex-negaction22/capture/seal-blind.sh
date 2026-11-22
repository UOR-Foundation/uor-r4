#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
./check-supplementary-prior.sh "$PWD"
./verify-novel-intents.sh "$PWD"
jq -e -f instruction-lengths.jq intent-novelty-planned.json > instruction-lengths.json
date -u +%FT%TZ > blind-seal.utc
sha256sum stage.sh seal-blind.sh collect.sh finalize.sh check-novelty.sh check-annotations.jq check-annotation-novelty.sh wordings.rs action-annotations.rs \
  action-annotations-planned.json action-annotations-planned.check owned-capture-target/release/action-annotations blind-seal.utc \
  SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 PRESEAL.sha256 git-novelty.sha256 immediate-predecessor.sha256 \
  frozen-inputs.sha256 reference-tool.sha256 manifest.json instruction-lengths.json > BLIND.sha256
sha256sum -c BLIND.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 PRESEAL.sha256 git-novelty.sha256 \
  immediate-predecessor.sha256 frozen-inputs.sha256 reference-tool.sha256 > predispatch-check.txt
test ! -s origin-main-novelty-hits.txt
