#!/usr/bin/env bash
set -euo pipefail
previous=$(realpath "${1:?prior stock capture}")
root=$(realpath "${2:?current new capture directory}")
cd "$root"
test ! -e tool
(cd "$previous" && sha256sum -c STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 CAPTURE-IDENTITIES.sha256) > predecessor-recipe-check.txt
find "$previous" -maxdepth 1 -type f \( -name '*.sh' -o -name '*.jq' \) ! -name stage.sh ! -name check-novelty.sh -exec cp {} . \;
cp -r "$previous/tool" .
cp "$previous/capture.patch" .
chmod u+w prepare-and-capture.sh check-supplementary-prior.sh verify-capture.sh tool/wordings.rs
cp wordings.rs tool/wordings.rs
sed -i 's/20261122-codex-direct-retry/20261122-codex-native-post/g' prepare-and-capture.sh check-supplementary-prior.sh
sed -i 's/11808/12064/' check-supplementary-prior.sh
sed -i 's/8608/8864/' verify-capture.sh
sha256sum "$previous"/{manifest.json,prior-index.json,QUESTION.sha256,STOCK.sha256,supplementary-prior-index.json} > immediate-predecessor.sha256
