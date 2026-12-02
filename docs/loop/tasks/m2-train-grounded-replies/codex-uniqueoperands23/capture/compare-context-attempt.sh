#!/usr/bin/env bash
set -euo pipefail

root=${1:?usage: compare-context-attempt.sh WICK_RUN_ROOT}
prior=$root/capture-context-attempt
final=$root/capture

(cd "$prior" && sha256sum -c --status BLIND.sha256 STOCK.sha256 frozen-inputs.sha256)
(cd "$final" && sha256sum -c --status CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256)

jq -en --slurpfile prior "$prior/manifest.json" --slurpfile final "$final/manifest.json" '
  def key: [.conditions.placement_pair,.conditions.placement] | tojson;
  def expected:
    sub("and the instruction never permits duplication"; "and copies are never allowed") |
    sub("and the instruction is never not final"; "and it is never not final");
  ($prior[0] | INDEX(key)) as $before |
  ($final[0] | map(. as $row | {new:$row, old:$before[$row|key]})) as $pairs |
  ($pairs|map(select(.new.id!=.old.id))) as $changed |
  ($pairs|map(select(.new.id==.old.id))) as $same |
  select(($pairs|length)==848 and ($same|length)==784 and ($changed|length)==64 and
    all($same[]; .new==.old) and
    all($changed[]; .old.turns[0]==.new.turns[0] and
      (.old.turns[1]|expected)==.new.turns[1] and
      (.old.conditions.condition=="prohibition" or .old.conditions.condition=="unsafe_double_negative"))) |
  {unchanged_scripts:($same|length), edited_controls:($changed|length)}
'

printf 'Context-limit exits in first capture: '
awk '$4 != "0" {print $1}' "$prior/exits.txt" |
while IFS= read -r id; do
    rg -q 'discrete script exceeds model context' "$prior/stderr/$id.txt"
    printf '.\n'
done | awk 'END {if (NR != 30) exit 1; print NR}'

jq -r --slurpfile prior "$prior/manifest.json" '
  ($prior[0] | INDEX(.id)) as $before | .[] | select($before[.id]) | .id
' "$final/manifest.json" |
while IFS= read -r id; do
    cmp "$prior/scripts/$id.json" "$final/scripts/$id.json"
    cmp "$prior/transcripts/$id.json" "$final/transcripts/$id.json"
    printf '.\n'
done | awk 'END {if (NR != 784) exit 1; print "Byte-identical stock transcripts: " NR}'
