#!/usr/bin/env bash
set -euo pipefail
cd "${1:?sealed capture staging directory}"
sha256sum -c CAPTURE-IDENTITIES.sha256 STOCK.sha256 PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 \
  SUPPLEMENTARY.sha256 INTENT-NOVELTY.sha256 REFERENCE-CROSSING.sha256 > capture-readback.txt
if test -e COUNT-RECOVERY.sha256; then
  sha256sum -c COUNT-RECOVERY.sha256 original-records.sha256 >> capture-readback.txt
fi
jq -ne --slurpfile fresh clause-annotations-planned.json --slurpfile prior supplementary-prior-index.json '
  ($fresh[0] | map(.clause_text) | unique) as $clauses |
  [$clauses[] as $clause | select(any($prior[0][]; any(.turns[]?; contains($clause)))) | $clause] as $hits |
  ($prior[0] | [.[].turns[]? | ascii_downcase] | unique) as $folded_turns |
  [$clauses[] as $clause | ($clause|ascii_downcase) as $folded |
    select(any($folded_turns[]; contains($folded))) | $clause] as $casefold_hits |
  {authored_clauses:($clauses|length), prior_rows:($prior[0]|length),
    exact_clause_hits:$hits, casefolded_clause_hits:$casefold_hits} |
  select(.authored_clauses==16 and .exact_clause_hits==[])
' > clause-novelty.json
jq -e --slurpfile physical audit/physical-spans.json --slurpfile spans terminal-role-spans.json \
  --slurpfile packet home-writer-input.json --slurpfile references reference-final.json \
  --slurpfile diff user-intent-diff.json -f check-final-clause-pairs.jq clause-annotations.json > pair-validity.json
jq -e '{
  valid_pairs:length,
  valid_rows:(map(.members|length)|add),
  negated_home_pairs:(map(select(.subgroup=="negated_home_stop"))|length),
  by_subgroup:(group_by(.subgroup) | map({subgroup:.[0].subgroup,pairs:length,
    second_stop_counts:([.[].members[].stock_second_stop]|group_by(.)|map({stop:.[0],rows:length}))})),
  job_home_first_difference_offsets:([.[].members[].first_job_home_difference]|group_by(.)|map({offset:.[0],rows:length})),
  reference_token_range:([.[].members[].reference_tokens]|[min,max]),
  reference_common_token_range:([.[].reference_common_tokens]|[min,max])
} | select(.valid_pairs==256 and .valid_rows==512 and .negated_home_pairs==128)' pair-validity.json > capture-census.json
sha256sum CAPTURE-IDENTITIES.sha256 validate-capture.sh check-final-clause-pairs.jq \
  clause-novelty.json pair-validity.json capture-census.json > FINAL-CLAUSE-CAPTURE.sha256
sha256sum -c FINAL-CLAUSE-CAPTURE.sha256 >> capture-readback.txt
