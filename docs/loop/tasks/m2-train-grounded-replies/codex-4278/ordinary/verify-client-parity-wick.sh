#!/usr/bin/env bash
set -euo pipefail
new=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$new/panel-input/predecessor-paths.sh"
old=$(realpath "${1:?sealed predecessor ordinary capture}")
current=$(realpath "${2:?sealed version-4 comparison capture}")
out=$(realpath -m "${3:?new parity directory}")
on_wick
[[ $old == "$new"/capture-* && $current == "$new"/capture-* && $out == "$new"/parity-* && ! -e $out ]]
(cd "$old" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$current" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
sha256sum "$0" "$old/SHA256SUMS" "$current/SHA256SUMS" > "$out/inputs.sha256"
awk -F '\t' '$1=="native" || $1=="correct" {print $1 FS $2 FS $4}' "$current/jobs.tsv" |
while IFS=$'\t' read -r arm cohort id; do
    origin="$old/$arm/$cohort/trace/$id.json"
    target="$current/$arm/$cohort/trace/$id.json"
    test -s "$origin" && test -s "$target"
    jq -S . "$origin" > "$out/previous.json"
    # The new observation fields mirror supplied fields independently. Compare
    # all inherited words including the full source, cursor and release history.
    jq -S 'del(.turns[].role_action_trace.bound_instruction.scope,
      .turns[].role_action_trace.bound_instruction.first_role,
      .turns[].role_action_trace.bound_instruction.pending,
      .turns[].role_action_trace.bound_instruction.release_status)' "$target" > "$out/current.json"
    cmp "$out/previous.json" "$out/current.json"
    printf '%s\t%s\t%s\n' "$arm" "$cohort" "$id"
done > "$out/checks.tsv"
test -s "$out/checks.tsv"
(cd "$out" && sha256sum inputs.sha256 checks.tsv previous.json current.json > SHA256SUMS)
