#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?sealed capture root}")
out="${2:?new census directory}"
mkdir "$out"
jq '
  [.[]|{class:.conditions.family,head:.focal.head}|select(.head!=null and .class!="familiar")]
  | unique_by(.head)' "$base/statement/manifest.json" > "$out/heads.json"
jq '[.[]|{id:.head,cohort:"positive",turns:[.head,.head]}]' "$out/heads.json" > "$out/heads-input.json"
readarray -t tools < <(awk '{print $2}' "$base/frozen-inputs.sha256")
"${tools[4]}" "${tools[2]}" "${tools[3]}" "$out/heads-input.json" > "$out/train-heads.json"
jq -ne --rawfile p "$base/prior-turns.txt" --slurpfile h "$out/heads.json" --slurpfile t "$out/train-heads.json" '
  $t[0].turn_occurrences as $train | {
    heads:[$h[0][] as $head | ($head.head) as $v |
      {class:$head.class, archive_substring:($p|contains($v)), train_bare:$train[$v].bare,
       train_leading_space:$train[$v].leading_space}],
    prior_snapshot_only:true
  } | select((.heads|length)==12 and all(.heads[]; (.train_bare|type)=="number" and (.train_leading_space|type)=="number"))' > "$out/check.json"
