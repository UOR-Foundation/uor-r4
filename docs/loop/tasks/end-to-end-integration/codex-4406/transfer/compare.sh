#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 5 ]] || { echo 'usage: compare.sh SEALED_PRIMARY_RUN SEALED_HELD_RUN SEALED_TRANSFER_PANEL PINNED_4404_OBSERVATION NEW_REPORT' >&2; exit 2; }
primary=$1
held=$2
panel=$3
permutation=$4
output=$5
here=$(dirname "$0")
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
for bundle in "$primary" "$held" "$panel"; do
  (cd "$bundle"; sha256sum -c --quiet --strict SEALED; sha256sum -c --quiet --strict members.sha256)
done
[[ $(sha "$permutation") == fc708151b1d40de01bc9e010dfa688c3fe34a7bc03b3aa22d397ed52ab307431 ]]
[[ ! -e "$output" ]]
report=$(
  for arm in frozen aligned swapped; do
    a=$primary/$arm
    b=$held/$arm
    jq -n -f "$here/compare.jq" --arg arm "$arm" \
      --arg fit_sha "$(sha "$a/features.jsonl")" --arg held_sha "$(sha "$b/features.jsonl")" \
      --slurpfile joins "$panel/joins.json" --slurpfile permutation "$permutation" \
      --slurpfile fit_teacher "$a/teacher.json" --slurpfile held_teacher "$b/teacher.json" \
      --slurpfile fit_frozen "$primary/frozen/teacher.json" --slurpfile held_frozen "$held/frozen/teacher.json" \
      --slurpfile fit_features "$a/features.jsonl" --slurpfile held_features "$b/features.jsonl" \
      --slurpfile ordinary "$a/ordinary/capture.jsonl" --slurpfile ordinary_manifest "$a/ordinary/manifest.json" ||
      exit 1
  done | jq -s --arg primary_seal "$(sha "$primary/SEALED")" --arg held_seal "$(sha "$held/SEALED")" \
              --arg panel_seal "$(sha "$panel/SEALED")" --arg permutation_sha "$(sha "$permutation")" \
      '{schema:"uor-r4.4406-held-wording-differential/1",status:"post-fit exploratory",
        primary_seal_sha256:$primary_seal,held_seal_sha256:$held_seal,
        panel_seal_sha256:$panel_seal,permutation_source_sha256:$permutation_sha,
        arms:.}'
)
(set -C; printf '%s\n' "$report" > "$output")
