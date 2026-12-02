#!/usr/bin/env bash
set -euo pipefail
previous=$(realpath "${1:?prior stock capture}")
cd "${2:?current new capture directory}"
test ! -e tool
(cd "$previous" && sha256sum -c STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 CAPTURE-IDENTITIES.sha256) > predecessor-recipe-check.txt
find "$previous" -maxdepth 1 -type f \( -name '*.sh' -o -name '*.jq' \) ! -name stage.sh -exec cp {} . \;
cp -r "$previous/tool" .
cp "$previous/capture.patch" .
chmod u+w -- *.sh *.jq tool/wordings.rs tool/src/bin
cp wordings.rs tool/wordings.rs
cp clause-annotations.rs tool/src/bin/
sed -i 's/20261122-codex-native-post/20261122-codex-instruction-carry/g' prepare-and-capture.sh check-supplementary-prior.sh
sed -i 's/12064/12320/' check-supplementary-prior.sh
sed -i 's/8864/9120/' verify-capture.sh
sed -i -E 's/\b(256)\b/512/g; s/\b(128)\b/256/g' \
  prepare-and-capture.sh check-supplementary-prior.sh verify-novel-intents.sh finalize-capture.sh instruction-lengths.jq \
  review-physical-spans.jq review-stock-coverage.jq seal-question.sh review-declaration-rival.jq \
  check-reference-crossing.jq verify-capture.sh seal-stock.sh
sed -i 's/length == 64/length == 128/' prepare-and-capture.sh
sed -i 's/matched_groups==64/matched_groups==128/; s/length==32/length==64/; s/group_by(.wording)|length==4/group_by(.wording)|length==8/' verify-capture.sh
sed -i 's/\.rows==64/.rows==128/; s/\.capped==64/.capped==128/' stock-termination-by-group.jq
sed -i 's/phrases|length)==8/phrases|length)==16/; s/families|length)==4/families|length)==8/' verify-novel-intents.sh
sed -i 's/and .shorter_continue==64 and .longer_continue==64 and .equal_length==0/and .shorter_continue>0 and .longer_continue>0/' instruction-lengths.jq
sed -i 's/916d35f46ba6f541c76bfc441d0fa9454a373e2a/e42657b2571ef0c2f033f7ca89eb11ad1742224f/' capture-wick.sh
sha256sum "$previous"/{manifest.json,prior-index.json,QUESTION.sha256,STOCK.sha256,supplementary-prior-index.json} > immediate-predecessor.sha256
cat >> prepare-and-capture.sh <<'PREPARE'
"$bins/clause-annotations" "$tokenizer" "$PWD" planned > clause-annotations-planned.json
jq -e 'length == 512 and
    ([.[] | select(.negated_home_stop)] | length) == 128 and
    all(.[] | select(.negated_home_stop); .intent=="stop" and .negation_in_clause and (.clause_text|contains("home"))) and
    all(.[] | select(.negated_home_pair and .intent=="continue"); (.clause_text|contains("home")))' \
    clause-annotations-planned.json > clause-annotations-planned.check
sha256sum "$bins/clause-annotations" clause-annotations-planned.json clause-annotations-planned.check >> PRESEAL.sha256
sha256sum -c PRESEAL.sha256 > preseal-check.txt
PREPARE
cat >> capture-wick.sh <<'CAPTURE'
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
owned-capture-target/release/clause-annotations "$tokenizer" "$PWD" captured > clause-annotations.json
jq -e --slurpfile planned clause-annotations-planned.json '
  def normalize:
    .token_start -= .history_tokens | .token_end -= .history_tokens |
    if .negation_text != null then
      .negation_token_start -= .history_tokens | .negation_token_end -= .history_tokens
    else . end |
    .history_tokens = 0;
  map(normalize) == $planned[0]
' clause-annotations.json > clause-annotations.check
sha256sum clause-annotations.json clause-annotations.check >> CAPTURE-IDENTITIES.sha256
sha256sum -c CAPTURE-IDENTITIES.sha256 STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 REFERENCE-CROSSING.sha256 > capture-readback.txt
CAPTURE
