#!/usr/bin/env bash
set -euo pipefail
first_panel=${1:?first frozen run}
confirmation=${2:?frozen confirmation run}
output=${3:?new readback directory}
audit=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$output"
test ! -e "$output/late-witness.jsonl"

for panel in initial confirmation; do
  run=$confirmation
  arms=(native previous wording correct swapped)
  if [[ $panel == initial ]]; then
    run=$first_panel
    arms=(native wording correct swapped)
  fi
  for arm in "${arms[@]}"; do
    jq -sr --arg panel "$panel" --arg arm "$arm" '
      . as $rows | ["first", "returned"][] as $phase |
      [$rows[] | .[$phase] as $attempt | $attempt.actions[] |
        select(($attempt.decision.prior_exact != true) or
               ($attempt.decision.physical_home != true) or
               (.offset != $attempt.decision.offset))] as $late |
      [$panel, $arm, $phase, ($rows|length), ($late|length),
       ($late|map(select(.event.decision=="selected"))|length),
       ($late|map(select(.event.decision=="abstained"))|length)] | @tsv
    ' "$run/published/fresh-$arm.jsonl"
  done
done > "$output/late-counts.tsv"

jq -r '. as $row | .first as $first | .first.actions[] |
  select(($first.decision.prior_exact != true) or
         ($first.decision.physical_home != true) or
         (.offset != $first.decision.offset)) | $row.id' \
  "$confirmation/published/fresh-correct.jsonl" | sort -u > "$output/late-ids.txt"

while read -r id; do
  traces=()
  for arm in native previous wording correct swapped; do
    traces+=("$confirmation/raw/fresh-$arm/trace/$id.json")
  done
  jq -cs --arg id "$id" -f "$audit/late-witness.jq" "${traces[@]}"
done < "$output/late-ids.txt" > "$output/late-witness.jsonl"
(cd "$output" && sha256sum late-counts.tsv late-ids.txt late-witness.jsonl > late.sha256)
