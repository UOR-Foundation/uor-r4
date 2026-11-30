#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
test "$(hostname -s)" = wick
test ! -e members.sha256
root=/mnt/plexpool/uor-r4-corpus/runs
prior=$root/20261127-codex-natural-reciprocal/custody-native-v2/native
sha256sum --strict -c sources.sha256 > source-check.log
jq -n --slurpfile input "$prior/train-input.jsonl" --slurpfile truth "$prior/train-truth.jsonl" \
  --slurpfile gold "$prior/train-gold.jsonl" -f select-train.jq > selected.private.json
jq -c '.[] | .rows[] | .[2]' selected.private.json > train-input.jsonl
jq -c '.[] | .rows[] | .[0]' selected.private.json > train-gold.jsonl
jq -c '.[] | .rows[] | .[1] | . + {passage: null} | del(.passage)' selected.private.json > train-truth.private.jsonl
jq -c '.[] as $f | ["original","edited"][] as $v | $f.questions[] |
  {case_id:($f.family+"-"+$v+"-"+.key),text:($f.passages[$v]+" "+.text)}' fresh.json > fresh-input.jsonl
jq -c '.[] as $f | ["original","edited"][] as $v | $f.questions[] |
  {case_id:($f.family+"-"+$v+"-"+.key),family:$f.family,variant:$v,question:.key,expected:.[ $v ]}' \
  fresh.json > fresh-grade.jsonl
jq -c '.rows[] | select(.id | startswith("025d587") or startswith("6baf6a5")) |
  {case_id:.id,text:.messages[0].content}' handoff.json > retention-input.jsonl
jq -c '.rows[] | select(.id | startswith("025d587") or startswith("6baf6a5")) |
  {case_id:.id,expected:.after.text,expected_ids:.after.generated_ids,expected_stop:.after.stop}' handoff.json > retention-grade.jsonl
jq -en --slurpfile all fresh-grade.jsonl --slurpfile retain retention-grade.jsonl \
  '($all|length)==12 and ($all|map(.case_id)|unique|length)==12 and
   ($all|map(select(.expected==null))|length)==3 and
   ($retain|length)==2 and all($retain[]; .expected_stop=="eos" and .expected_ids[-1]==1)' >/dev/null
jq -c '{train_pairs:length, articles:([.[]|.rows[0][1].article]|unique|length),
  positive_pairs:([.[]|select(all(.rows[]; .[0].start!=null))]|length),
  mixed_pairs:([.[]|select(any(.rows[]; .[0].start==null))]|length),
  fresh_prompts:12, fresh_unsupported:3, retention:2}' selected.private.json > census.json
sha256sum prepare.sh select-train.jq fresh.json rules.md sources.sha256 handoff.json source-check.log \
  selected.private.json train-{input,gold}.jsonl train-truth.private.jsonl fresh-{input,grade}.jsonl \
  retention-{input,grade}.jsonl census.json > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256
cat census.json
