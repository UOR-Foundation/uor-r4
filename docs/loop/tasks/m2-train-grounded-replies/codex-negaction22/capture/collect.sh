#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
test ! -e transcripts
sha256sum -c BLIND.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 PRESEAL.sha256 git-novelty.sha256 \
  immediate-predecessor.sha256 frozen-inputs.sha256 reference-tool.sha256 > predispatch-check.txt
test ! -s origin-main-novelty-hits.txt
date -u +%FT%TZ > capture-start.utc
owned-capture-target/release/third-period-ordinary-capture "$PWD" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
