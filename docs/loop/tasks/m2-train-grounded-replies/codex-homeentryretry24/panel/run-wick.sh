#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel root}")
setname=${2:?fresh or regress}
bin=$(realpath "${3:?ordinary client}")
out=$(realpath -m "${4:?new raw output root}")
arm=${5:?baseline, entry, opener, both, wrong_entry or wrong_opener}

case "$setname" in fresh|regress) ;; *) exit 2 ;; esac
case "$arm" in
    baseline) flags=() ;;
    entry) flags=(--question-reader-home-entry) ;;
    opener) flags=(--question-reader-keep-opening) ;;
    both) flags=(--question-reader-home-entry --question-reader-keep-opening) ;;
    wrong_entry) flags=(--question-reader-home-rival) ;;
    wrong_opener) flags=(--question-reader-home-rival --question-reader-keep-opening) ;;
    *) echo "Invalid ablation arm: $arm" >&2; exit 2 ;;
esac
set -- --question-reader-pair-agreement --question-reader-role --question-reader-cursor "${flags[@]}"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")
dir="$panel/$setname"
mkdir "$out"
mkdir "$out"/{plain,trace,replay,failures}
sha256sum "$bin" "${fixed[1]}" "${fixed[2]}" "$dir/reference.json" "$0" > "$out/runtime.sha256"
printf '%s\n' "$bin" "$@" > "$out/ablation.txt"
date -u +%FT%T.%NZ > "$out/start.utc"
export out bin dir MODEL="${fixed[1]}" CODEC="${fixed[2]}"
jq -r '.[].id' "$dir/reference.json" | xargs -P4 -I '{}' bash -c '
  set -euo pipefail
  id=$1; shift
  args=(--discrete "$MODEL" --tokenizer "$CODEC" --protocol 2 --max-tokens 48
    "$@" --script "$dir/scripts/$id.json")
  for mode in plain trace replay; do
    flags=()
    if [[ $mode != plain ]]; then flags=(--question-reader-trace); fi
    code=0
    "$bin" "${args[@]}" "${flags[@]}" > "$out/$mode/$id.json" 2> "$out/$mode/$id.txt" || code=$?
    printf "%s\n" "$code" > "$out/$mode/$id.exit"
  done
  mismatch=0
  cmp -s "$out/trace/$id.exit" "$out/replay/$id.exit" || mismatch=1
  cmp -s "$out/trace/$id.json" "$out/replay/$id.json" || mismatch=1
  cmp -s "$out/trace/$id.txt" "$out/replay/$id.txt" || mismatch=1
  cmp -s "$out/plain/$id.exit" "$out/trace/$id.exit" || mismatch=1
  if [[ $(cat "$out/plain/$id.exit") == 0 ]]; then
    jq -Se . "$out/plain/$id.json" > "$out/plain/$id.normal"
    jq -Se "del(.turns[].question_reader_trace)" "$out/trace/$id.json" > "$out/trace/$id.normal"
    cmp -s "$out/plain/$id.normal" "$out/trace/$id.normal" || mismatch=1
  else
    cmp -s "$out/plain/$id.json" "$out/trace/$id.json" || mismatch=1
    cmp -s "$out/plain/$id.txt" "$out/trace/$id.txt" || mismatch=1
  fi
  if (( mismatch )); then
    printf "%s\n" "plain observer or fresh traced replay mismatch" > "$out/failures/$id"
  fi
' home-entry '{}' "$@"
date -u +%FT%T.%NZ > "$out/end.utc"
while read -r id; do
    code=$(cat "$out/trace/$id.exit")
    if [[ $code == 0 ]]; then
        jq -ce --arg id "$id" '{id:$id,exit:0,record:.}' "$out/trace/$id.json"
    else
        jq -nc --arg id "$id" --argjson code "$code" '{id:$id,exit:$code,record:null}'
    fi
done < <(jq -r '.[].id' "$dir/reference.json") > "$out/rows.jsonl"
find "$out/failures" -type f -printf '%f\n' | LC_ALL=C sort > "$out/replay-mismatches.txt"
(cd "$out" && find . -type f ! -name raw.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256)
test ! -s "$out/replay-mismatches.txt"
