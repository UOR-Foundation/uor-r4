#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
sha256sum -c CAPTURE.sha256 PRESEAL.sha256 QUESTION-TOOL.sha256 immediate-predecessor.sha256 > question-input-check.txt
tokenizer=$(awk 'NR==3 {print $2}' frozen-inputs.sha256)
owned-capture-target/release/question-bounds "$tokenizer" terminal-role-spans.json > question-bounds.json
jq -e --slurpfile labels manifest.json '
  INDEX($labels[0][]; .id) as $rows |
  select(length==256 and (map(.id)|unique|length)==256) |
  group_by($rows[.id].ending) |
  map({
    ending: $rows[.[0].id].ending,
    rows:length,
    question_lengths:(map(.question_end-.question_start)|unique),
    final_word_ids:(map(.question_token_ids[-2])|unique),
    question_mark_ids:(map(.question_token_ids[-1])|unique)
  }) |
  select(length==2 and all(.[]; .rows==128 and (.final_word_ids|length)==1))
' question-bounds.json > question-summary.json
sha256sum CAPTURE.sha256 QUESTION-TOOL.sha256 seal-question.sh question-input-check.txt question-bounds.json question-summary.json \
  immediate-predecessor.sha256 immediate-predecessor-check.txt prior-index.json \
  git-novelty.sha256 git-novelty-check.txt > QUESTION.sha256
sha256sum -c QUESTION.sha256 > question-check.txt
