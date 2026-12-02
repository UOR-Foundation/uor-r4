#!/usr/bin/env bash
set -euo pipefail
cd "${1:?fresh Wick capture directory}"
previous=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-final-clause/capture
test ! -e tool
(cd "$previous" && sha256sum -c FINAL-CLAUSE-CAPTURE.sha256 STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 CAPTURE-IDENTITIES.sha256) > predecessor-recipe-check.txt
find "$previous" -maxdepth 1 -type f \( -name '*.sh' -o -name '*.jq' \) ! -name stage.sh ! -name check-novelty.sh -exec cp {} . \;
cp -r "$previous/tool" .
cp "$previous/capture.patch" .
chmod u+w -- prepare-and-capture.sh check-supplementary-prior.sh verify-novel-intents.sh verify-capture.sh tool/wordings.rs tool/src/bin
cp wordings.rs tool/wordings.rs
cp action-annotations.rs tool/src/bin/
sed -i '/^"\$bins\/clause-annotations"/,$d' prepare-and-capture.sh
sed -i 's@20261122-codex-instruction-carry@20261122-codex-final-clause@g' prepare-and-capture.sh check-supplementary-prior.sh
sed -i 's/12320/12832/' check-supplementary-prior.sh
sed -i 's/9120/9632/' verify-capture.sh
cp check-annotation-novelty.sh verify-novel-intents.sh
sha256sum "$previous"/{manifest.json,prior-index.json,QUESTION.sha256,STOCK.sha256,supplementary-prior-index.json,FINAL-CLAUSE-CAPTURE.sha256} > immediate-predecessor.sha256
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target \
  --bin third-period-ordinary-capture --bin home-source-entry --bin user-intent-diff \
  --bin question-bounds --bin action-annotations > build.log 2>&1
bins=owned-capture-target/release
sha256sum tool/src/bin/question-bounds.rs "$bins/question-bounds" > QUESTION-TOOL.sha256
"$bins/third-period-ordinary-capture" "$PWD" prepare
./prepare-and-capture.sh "$PWD"
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
"$bins/action-annotations" "$tokenizer" "$PWD" planned > action-annotations-planned.json
jq -e -f check-annotations.jq action-annotations-planned.json > action-annotations-planned.check
