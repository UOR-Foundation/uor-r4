#!/usr/bin/env bash
set -euo pipefail
[[ $# == 5 ]] || { echo 'usage: diagnose.sh SEALED_RUN SEALED_EVAL_PANEL PERMUTATION_SOURCE ARM NEW_OUTPUT' >&2; exit 2; }
out=$1
panel=$2
perm=$3
arm=$4
new=$5
[[ $arm == frozen || $arm == repeated || $arm == diverse ]]
[[ ! -e $new && $(cat "$out/exit-code") == 0 ]]
[[ $(sha256sum "$perm" | cut -d' ' -f1) == fc708151b1d40de01bc9e010dfa688c3fe34a7bc03b3aa22d397ed52ab307431 ]]
(cd "$out"; sha256sum --quiet -c SEALED; sha256sum --quiet -c "../$(basename "$out")-members.sha256")
(cd "$panel"; sha256sum --quiet -c SEALED; sha256sum --quiet -c members.sha256)
src=$(dirname "$0")
arm_dir=$out/$arm
[[ $(sha256sum "$arm_dir/conditional/features.jsonl" | cut -d' ' -f1) == $(jq -er .feature_tape_sha256 "$arm_dir/conditional/teacher.json") ]]
result=$(jq -n --arg arm "$arm" --slurpfile teacher "$arm_dir/conditional/teacher.json" \
  --slurpfile grade "$out/grade.json" --slurpfile joins "$panel/joins.jsonl" --slurpfile perm "$perm" \
  --slurpfile features "$arm_dir/conditional/features.jsonl" --slurpfile ordinary "$arm_dir/ordinary/capture.jsonl" \
  -f "$src/diagnose.jq")
( set -o noclobber; printf '%s\n' "$result" > "$new" )
