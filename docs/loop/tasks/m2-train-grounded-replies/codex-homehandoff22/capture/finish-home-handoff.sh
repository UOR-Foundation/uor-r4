#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
base=/mnt/plexpool/uor-r4-corpus/runs
prior=$base/20261121-codex-assistant-next/capture
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
./check-provenance.sh "$PWD"
period=$(jq -er '.model.vocab["."]' "$tokenizer")
jq -e --slurpfile manifest manifest.json --slurpfile refs reference-final.json \
  --slurpfile homes home-source-spans.json --slurpfile jobs source-spans.json \
  --slurpfile assistants expected-first-assistant-openers.json --argjson period_id "$period" \
  -f home-rivals.jq home-writer-input.json > home-rivals.json
jq '{
  rows:length,pairs:(map(.pair_id)|unique|length),
  job_home_shared_first_token_rows:([.[]|select(.shared_first_token_id==.historical_job_tokens[0])]|length),
  distinct_nonoverlapping_selected_rivals:([.[]|select(.selected_control.address!=.home_source_start and (.selected_control.inside_home_span|not))]|length),
  selected_rivals_by_segment:(group_by(.selected_control.segment)|map({segment:.[0].selected_control.segment,rows:length})),
  candidate_rivals_by_count:(group_by(.same_token_rivals|length)|map({count:(.[0].same_token_rivals|length),rows:length})),
  first_disagreement_offsets:(group_by(.first_job_home_disagreement)|map({offset:.[0].first_job_home_disagreement,rows:length}))
}' home-rivals.json > home-rival-summary.json
jq -e --slurpfile previous "$prior/manifest.json" '
  def normalized: map(. as $row |
    {wording,intent,request:(.turns[1] | split($row.home_value) | join("{home}"))}) | unique;
  normalized == ($previous[0]|normalized)
' manifest.json > historical-wording.check
jq -e '
  map([.job_value,.home_value]) | unique as $roles |
  ($roles|length)==16 and all($roles[]; reverse as $swap | any($roles[]; . == $swap))
' manifest.json > role-swap.check
diff -u novelty-scan-paths.txt inherited-text-scan-paths.txt > inherited-text-scan-missing.diff || test "$?" = 1
strict_capture_inputs=(
  PROVENANCE.sha256 GRADING-INPUTS.sha256 CAPTURE.sha256 PRESEAL.sha256
  reference-tool.sha256 reference-tool.readback reference-final.json reference-final.utc
  home-rivals.jq home-rivals.json home-rival-summary.json finish-home-handoff.sh
  historical-wording.check role-swap.check role-swap-first-jq-attempt.check novelty-scan.stderr
  inherited-text-scan-attempt.stderr inherited-text-scan-paths.txt inherited-text-scan-missing.diff
  origin-main-novelty-hits.txt origin-main-novelty-revision.txt
)
sha256sum "${strict_capture_inputs[@]}" > HOME-HANDOFF.sha256
sha256sum -c HOME-HANDOFF.sha256 > HOME-HANDOFF.readback
