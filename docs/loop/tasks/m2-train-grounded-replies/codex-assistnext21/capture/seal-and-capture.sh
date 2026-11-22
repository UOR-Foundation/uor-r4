#!/usr/bin/env bash
set -euo pipefail
cd "${1:?provide Wick capture directory}"
base=/mnt/plexpool/uor-r4-corpus/runs
prior="$base/20261121-codex-key-swap/capture"
sha256sum -c "$prior/checked-prior-manifests.sha256" > inherited-prior-hashes-check.txt
{
  cat "$prior/checked-prior-manifest-paths.txt"
  printf "%s\n" "$prior/manifest.json"
  find "$base" -maxdepth 4 -path "$base/20261121-codex-*/manifest.json" |
    awk '$0 !~ /\/archive-readback\./ && $0 !~ /20261121-codex-assistant-next\//'
} | sort -u > checked-prior-manifest-paths.txt
xargs sha256sum < checked-prior-manifest-paths.txt > checked-prior-manifests.sha256
jq -s 'map(select(type=="array")) | add | map({id,turns,value,job_value,home_value})'   "$prior/past-capture-index.json" $(cat checked-prior-manifest-paths.txt) > prior-comparison-index.json
jq -e --slurpfile past prior-comparison-index.json --slurpfile turns turns.json --slurpfile values values.json '
  def shared($a;$b): [$a[] as $item | select($b | index($item)) | $item] | unique | length;
  {past_rows:($past[0]|length),
   distinct_prior_ids:($past[0]|map(.id)|unique|length),
   fresh_rows:length,
   shared_ids:shared(map(.id);$past[0]|map(.id)),
   shared_values:shared($values[0];$past[0]|[.[]|.value,.job_value,.home_value]),
   shared_complete_turns:shared($turns[0];$past[0]|[.[].turns[]?])} |
  select(.past_rows >= 4640 and .shared_ids == 0 and .shared_values == 0 and .shared_complete_turns == 0)
' manifest.json > prior-overlap.json
test ! -s novelty-hits.txt
{
  find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum
  sha256sum fresh-values.patch prepare-wick.sh validate-capture.sh seal-and-capture.sh     expected-openers.jq frozen-inputs.sha256 frozen-inputs-check.txt build.log     manifest.json source-spans.json home-source-spans-planned.json user-intent-diff-planned.json     reference-cap-check.json reference-cap-summary.json preseal-balance.json     old-capture-overlap.json past-capture-index.json turns.json values.json     train-overlap.json train-value-input.json train-value-overlap.json     novelty-hits.txt novelty-needles.txt novelty-scan-paths.txt inherited-prior-hashes-check.txt     checked-prior-manifest-paths.txt checked-prior-manifests.sha256 prior-comparison-index.json prior-overlap.json     owned-capture-target/release/{third-period-ordinary-capture,user-intent-diff,home-source-entry}
} > PRESEAL.sha256
sha256sum -c PRESEAL.sha256 > preseal-check.txt
date -u +%FT%TZ > capture-start.utc
owned-capture-target/release/third-period-ordinary-capture "$PWD" capture > capture.stdout 2> exits.txt
date -u +%FT%TZ > capture-end.utc
./validate-capture.sh "$PWD"
jq -es -f expected-openers.jq records.jsonl > expected-first-assistant-openers.json
jq 'group_by([.expected_token_id,.expected_successor_token_id]) |
    map({expected_token_id:.[0].expected_token_id,expected_is_you:.[0].expected_is_you, expected_successor_token_id:.[0].expected_successor_token_id, expected_successor_is_live:.[0].expected_successor_is_live,
         rows:length, distinct_original_replies:(map(.original_reply_text)|unique|length),
         openers:(map(.original_reply_text|split(" ")|.[1])|unique)})'    expected-first-assistant-openers.json > opener-summary.json
sha256sum CAPTURE.sha256 expected-first-assistant-openers.json opener-summary.json > GRADING-INPUTS.sha256
sha256sum -c GRADING-INPUTS.sha256
