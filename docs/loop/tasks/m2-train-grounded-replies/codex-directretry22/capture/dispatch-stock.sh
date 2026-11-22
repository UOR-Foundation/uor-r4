#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
test ! -s origin-main-novelty-hits.txt
./check-supplementary-prior.sh "$PWD"
sha256sum -c SUPPLEMENTARY.sha256 > supplementary-predispatch-check.txt
sha256sum -c PRESEAL.sha256 git-novelty.sha256 immediate-predecessor.sha256 frozen-inputs.sha256 reference-tool.sha256 > predispatch-check.txt
date -u +%FT%TZ > capture-start.utc
owned-capture-target/release/third-period-ordinary-capture "$PWD" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
