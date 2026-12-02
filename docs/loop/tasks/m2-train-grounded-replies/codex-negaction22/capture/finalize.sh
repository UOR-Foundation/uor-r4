#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
test -s capture-end.utc
sha256sum -c BLIND.sha256 > blind-readback.txt
./finalize-capture-expanded.sh "$PWD" > finalize-expanded.log 2>&1
./seal-question.sh "$PWD" > question.log 2>&1
jq -e -f check-reference-crossing-expanded.jq reference-final.json > reference-crossing.json
sha256sum check-reference-crossing-expanded.jq reference-crossing.json > REFERENCE-CROSSING.sha256
./seal-stock.sh "$PWD"
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
owned-capture-target/release/action-annotations "$tokenizer" "$PWD" captured > action-annotations.json
jq -e -f check-annotations.jq action-annotations.json > action-annotations.check
cmp action-annotations.check action-annotations-planned.check
jq -e --slurpfile planned action-annotations-planned.json '
  map(.history_tokens as $history |
    .history_tokens = 0 |
    (.clause,.action,(.negator|select(.!=null)),(.negated_action|select(.!=null))).token_range |= map(. - $history)
  ) == $planned[0]
' action-annotations.json > planned-vs-captured-annotations.check
jq -e '.first_reply_range==[13,13] and .rows==512' audit/physical-spans-summary.json > first-reply-length.check
sha256sum BLIND.sha256 STOCK.sha256 CAPTURE.sha256 QUESTION.sha256 PRESEAL.sha256 SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 \
  REFERENCE-CROSSING.sha256 git-novelty.sha256 action-annotations.json action-annotations.check planned-vs-captured-annotations.check \
  first-reply-length.check home-writer-input.json reference-final.json manifest.json question-bounds.json terminal-role-spans.json \
  records.jsonl user-intent-diff.json instruction-lengths.json > NEGATOR-ACTION-CAPTURE.sha256
sha256sum -c NEGATOR-ACTION-CAPTURE.sha256 BLIND.sha256 STOCK.sha256 CAPTURE.sha256 QUESTION.sha256 PRESEAL.sha256 \
  SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 REFERENCE-CROSSING.sha256 git-novelty.sha256 > capture-readback.txt
