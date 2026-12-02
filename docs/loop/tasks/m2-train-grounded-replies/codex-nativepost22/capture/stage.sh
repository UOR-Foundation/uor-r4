#!/usr/bin/env bash
set -euo pipefail
predecessor=$(realpath "${1:?predecessor capture recipe}")
root=$(realpath "${2:?empty Wick capture directory}")
cd "$root"
test ! -e tool/main.rs
(
    cd "$predecessor"
    sha256sum -c STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256
) > predecessor-recipe-check.txt
cp "$predecessor"/*.sh "$predecessor"/*.jq .
cp -r "$predecessor/tool" .
cp wordings.rs tool/wordings.rs
patch -p1 --batch < capture.patch
