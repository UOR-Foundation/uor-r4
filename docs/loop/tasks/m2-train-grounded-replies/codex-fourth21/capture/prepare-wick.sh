#!/usr/bin/env bash
set -euo pipefail
cd "${1:?provide Wick capture directory}"
root=$PWD
prior=/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-third-period/capture
bins=owned-capture-target/release
tokenizer=$(awk 'NR == 3 {print $2}' frozen-inputs.sha256)
train=$(awk 'NR == 4 {print $2}' frozen-inputs.sha256)
scan=$(awk 'NR == 5 {print $2}' frozen-inputs.sha256)
sha256sum -c frozen-inputs.sha256 > frozen-inputs-check.txt
CARGO_TARGET_DIR="$root/owned-capture-target" cargo build --release --offline --locked --manifest-path tool/Cargo.toml > build.log 2>&1
"$bins/third-period-ordinary-capture" "$root" prepare
"$bins/user-intent-diff" "$tokenizer" "$root" planned > user-intent-diff-planned.json
"$bins/home-source-entry" "$tokenizer" "$root" planned > home-source-spans-planned.json
jq -s 'add | map({id, turns, value, job_value, home_value})' "$prior/past-capture-index.json" "$prior/manifest.json" > past-capture-index.json
jq '[.[].turns[]] | unique' manifest.json > turns.json
jq '[.[] | .job_value,.home_value] | unique' manifest.json > values.json
jq -r '.[]' turns.json values.json > novelty-needles.txt
jq -e --slurpfile turns turns.json --slurpfile values values.json '
  (group_by(.pair_id) | map(select(length == 2 and (map(.intent) | sort) == ["continue","stop"]))) as $pairs |
  {pairs:($pairs|length),rows:length,by_wording_intent:(group_by([.wording,.intent]) |
    map({wording:.[0].wording,intent:.[0].intent,rows:length})),
    distinct_values:($values[0]|length),distinct_complete_turns:($turns[0]|length)} |
  select(.pairs==64 and .rows==128 and .distinct_values==16 and .distinct_complete_turns==144 and
    (.by_wording_intent | length==8 and all(.[]; .rows==16)))
' manifest.json > preseal-balance.json
jq -e --slurpfile past past-capture-index.json --slurpfile turns turns.json --slurpfile values values.json '
  def shared($a;$b): [$a[] as $item | select($b | index($item)) | $item] | unique | length;
  {past_rows:($past[0]|length),fresh_rows:length,
   shared_ids:shared(map(.id);$past[0]|map(.id)),
   shared_values:shared($values[0];$past[0]|[.[]|.value,.job_value,.home_value]),
   shared_complete_turns:shared($turns[0];$past[0]|[.[].turns[]])} |
  select(.past_rows==1792 and .shared_ids==0 and .shared_values==0 and .shared_complete_turns==0)
' manifest.json > old-capture-overlap.json
jq 'map(.turns = [.job_value,.home_value])' manifest.json > train-value-input.json
"$scan" "$tokenizer" "$train" manifest.json > train-overlap.json
"$scan" "$tokenizer" "$train" train-value-input.json > train-value-overlap.json
jq -e '(.turn_occurrences | length == 144 and all(.[]; .bare == 0 and .leading_space == 0))' train-overlap.json
jq -e '(.turn_occurrences | length == 16 and all(.[]; .bare == 0 and .leading_space == 0))' train-value-overlap.json
jq 'group_by(.intent) | map({intent:.[0].intent,rows:length,min_tokens_through_eos:(map(.tokens_through_eos)|min),max_tokens_through_eos:(map(.tokens_through_eos)|max)})' reference-cap-check.json > reference-cap-summary.json
