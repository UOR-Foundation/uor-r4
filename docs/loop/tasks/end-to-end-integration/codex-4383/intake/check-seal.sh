#!/usr/bin/env bash
set -euo pipefail
umask 077

tool=$1
runs=$2
freeze=$3
output=$4
mkdir "$output"
printf 'case\tresult\n'
for control in changed_original_position missing_pair cross_partition; do
  mutation="$output/$control"
  mkdir "$mutation"
  cp "$freeze/"*.json* "$mutation/"
  chmod u+w "$mutation/"*
  case "$control" in
    changed_original_position)
      file=fit-inputs.jsonl
      # Move one occurrence to a different original position carrying its exact ID.
      jq -c 'if input_line_number == 1 then
        . as $row |
        first(range(0; (.candidates | length)) as $i |
          $row.candidates[$i] as $prior |
          $row.candidates[] |
          select(.id == $prior.id and .absolute != $prior.absolute) |
          [$i, .absolute]) as [$i, $address] |
        .candidates[$i].absolute = $address
        else . end' "$freeze/$file" > "$mutation/$file"
      ;;
    missing_pair)
      file=fit-pairs.jsonl
      tail -n +2 "$freeze/$file" > "$mutation/$file"
      ;;
    cross_partition)
      file=fit-pairs.jsonl
      jq -c 'if input_line_number == 1 then .partition = "internal_reserve" else . end' \
        "$freeze/$file" > "$mutation/$file"
      ;;
  esac
  digest=$(sha256sum "$mutation/$file")
  jq --arg file "$file" --arg digest "${digest%% *}" '.members[$file] = $digest' \
    "$freeze/FREEZE.json" > "$mutation/FREEZE.json"
  if "$tool" grade-fit "$runs" "$mutation" "$mutation/grade" > "$mutation/result.txt" 2>&1 ||
    ! grep -Fq "sealed freeze does not reproduce: $file" "$mutation/result.txt" ||
    [[ -e "$mutation/grade" ]]; then
    printf '%s\tFAIL\n' "$control"
    exit 1
  fi
  printf '%s\trefused before fit annotation decoding\n' "$control"
done
