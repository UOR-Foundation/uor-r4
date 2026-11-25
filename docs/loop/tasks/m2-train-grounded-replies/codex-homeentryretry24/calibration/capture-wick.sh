#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?separate calibration root}")
base=$(dirname "$root")
original="$base/20261124-codex-homeentryretry"
independent="$base/20261124-codex-homeentryretry-independent"
test "$root" = "$base/20261124-codex-homeentryretry-calibration"
test -s "$independent/raw/end.utc"
cd "$root"
sha256sum --strict --quiet -c recipe/inputs.sha256
mapfile -t fixed < <(awk 'NR<=5 {print $2}' recipe/inputs.sha256)
mapfile -t scripts < <(awk '$2 ~ /\/fresh\/scripts\// {print $2}' recipe/inputs.sha256)
test "${#scripts[@]}" -eq 4
mkdir raw source
cp "$independent/raw/end.utc" secondary-end.utc
date -u +%FT%T.%NZ > raw/start.utc
jq -e '[.[] | select(.wording=="records" and .horizon==1 and .completion=="continue" and .order==0)] |
  if length != 4 then error("unexpected case count") else . end' "${fixed[4]}" > source/reference.json

base_flags=(--discrete "${fixed[2]}" --tokenizer "${fixed[3]}" --protocol 2 --max-tokens 48
  --question-reader-pair-agreement --question-reader-role --question-reader-cursor --question-reader-keep-opening)
mkdir source/scripts
for script in "${scripts[@]}"; do
  cp "$script" source/scripts/
done

for version in conditional revised; do
  binary=${fixed[0]}
  if [[ $version == revised ]]; then binary=${fixed[1]}; fi
  for arm in opener both; do
    flags=("${base_flags[@]}")
    if [[ $arm == both ]]; then flags+=(--question-reader-home-entry); fi
    label="$version-$arm"
    mkdir -p "raw/$label"/{plain,trace}
    printf '%s\n' "$binary" "${flags[@]}" > "raw/$label/command.txt"
    for script in "${scripts[@]}"; do
      name=${script##*/}
      for mode in plain trace; do
        out="raw/$label/$mode"
        option=()
        if [[ $mode == trace ]]; then option+=(--question-reader-trace); fi
        "$binary" "${flags[@]}" "${option[@]}" --script "source/scripts/$name" > "$out/$name" 2> "$out/$name.stderr"
        if [[ $version == conditional ]]; then
          mkdir -p "source/$arm/$mode"
          cp "$original/raw/fresh-$arm/$mode/$name" "source/$arm/$mode/"
          cmp "$out/$name" "source/$arm/$mode/$name"
        fi
      done
      cmp <(jq -Se . "raw/$label/plain/$name") \
          <(jq -Se 'del(.turns[].question_reader_trace)' "raw/$label/trace/$name")
      jq -ce --arg label "$label" --arg id "${name%.json}" '{label:$label,id:$id,record:.}' \
        "raw/$label/trace/$name" >> raw/rows.jsonl
    done
  done
done
test "$(wc -l < raw/rows.jsonl)" -eq 16
date -u +%FT%T.%NZ > raw/end.utc
find raw source recipe -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > capture.sha256
sha256sum --strict --quiet -c capture.sha256
