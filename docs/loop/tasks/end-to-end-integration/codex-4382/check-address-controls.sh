#!/usr/bin/env bash
# Exercise the inner join even when a different address carries every correct ID.
set -euo pipefail
umask 077
[[ $# -eq 3 ]] || { echo 'usage: check-address-controls.sh COMPLETED_INVENTORY ORIGINAL_CASES NEW_CONTROL_DIR' >&2; exit 64; }
unit=$(cd "$(dirname "$0")" && pwd)
input=$(realpath -e "$1")
cases=$(realpath -e "$2")
mkdir "$3"
out=$(cd "$3" && pwd)
bash "$unit/check-address-rivals.sh" "$input" "$cases" "$out/original"
jq -nc --slurpfile all "$cases" --slurpfile inventory "$input/candidates.jsonl" '
  $all[] as $row | if $row.id!=154 then $row else
    $row.true.source_range as [$start,$end] |
    ($inventory[]|select(.id==$row.id)|.turns[0]) as $turn |
    ($turn.occurrences|map(.id)) as $ids |
    first(range(0;$ids|length) as $r |
      ($r+$turn.content_token_range.start) as $at |
      select($at!=$start and $ids[$r:$r+$end-$start]==$row.true.emitted_ids) |
      [$at,$at+$end-$start]) as $other |
    $row | .true.source_range=$other
  end' > "$out/wrong-cases.jsonl"
test "$(wc -l < "$out/wrong-cases.jsonl")" -eq 178
jq -c 'if .id==1 then .first_id_rivals.same_turn=((.first_id_rivals.same_turn//0)+1) else . end' \
  "$input/grading/rows.jsonl" > "$out/wrong-count.jsonl"
reject() {
  local name=$1 expected=$2 altered_cases=$3 grades=$4
  if jq -ne --slurpfile cases "$altered_cases" --slurpfile candidates "$input/candidates.jsonl" \
      --slurpfile grades "$grades" -f "$unit/address-rivals.jq" > "$out/$name.json" 2> "$out/$name.err"; then
    echo "unexpected acceptance: $name" >&2
    exit 1
  fi
  grep -Fq "$expected" "$out/$name.err"
  printf '%s\trefused\n' "$name"
}
reject identical_tokens_wrong_occurrence 'historical source address' "$out/wrong-cases.jsonl" "$input/grading/rows.jsonl"
reject wrong_rival_count 'independent rival count' "$cases" "$out/wrong-count.jsonl"
