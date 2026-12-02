#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel root}")
group=${2:?fresh, regress or stops}
bin=$(realpath "${3:?ordinary client}")
out=$(realpath -m "${4:?new raw output root}")
arm=${5:?native or correct}
shift 5

case "$group" in fresh|regress|stops) ;; *) exit 2 ;; esac
case "$arm" in native|correct) ;; *) exit 2 ;; esac
third=none
extras=()
while (( $# )); do
    case "$1:${2:-}" in
        --third-policy:native|--third-policy:correct|--third-policy:swapped)
            test "$third" = none
            third=$2
            ;;
        --question-reader-job-anchor:question|--question-reader-job-anchor:native|--question-reader-job-anchor:declaration|\
        --question-reader-repeat-next:generated|--question-reader-repeat-next:native|--question-reader-repeat-next:wrong-user|\
        --question-reader-repeat-value:native|--question-reader-repeat-value:original|--question-reader-repeat-value:rival)
            extras+=("$1" "$2")
            ;;
        *) echo "Unsupported capture option: $1" >&2; exit 2 ;;
    esac
    shift 2
done

dir="$panel/$group"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")
base=(--question-reader-pair-agreement --question-reader-role --question-reader-cursor
    --question-reader-home-entry --question-reader-keep-opening)
mkdir "$out"
mkdir "$out"/{plain,trace,replay,failures}
action_table="$panel/oracle/$group.json"
sha256sum "$bin" "${fixed[1]}" "${fixed[2]}" "$dir/runtime-ids.txt" "$action_table" "$0" > "$out/runtime.sha256"
printf '%s\n' "$bin" "${base[@]}" "${extras[@]}" "home=$arm" "third=$third" > "$out/ablation.txt"
jq -er --arg arm "$arm" --arg third "$third" '.[] |
  [.id, (if $arm=="correct" then .home_release else "none" end),
   (if $third=="none" or $third=="native" then $third else .[$third] end)] | @tsv' \
    "$action_table" > "$out/dispatch.tsv"
cmp "$dir/runtime-ids.txt" <(cut -f1 "$out/dispatch.tsv")
date -u +%FT%T.%NZ > "$out/start.utc"
export out bin dir MODEL="${fixed[1]}" CODEC="${fixed[2]}"
xargs -P4 -n3 bash -c '
  set -euo pipefail
  id=${@: -3:1}
  home=${@: -2:1}
  third=${@: -1}
  base=("${@:1:$#-3}")
  action=()
  case "$home" in
    none) ;;
    stop|repeat) action+=(--question-reader-home-action "$home") ;;
    *) exit 2 ;;
  esac
  case "$third" in
    none) ;;
    native|stop|home) action+=(--question-reader-third-release "$third") ;;
    *) exit 2 ;;
  esac
  args=(--discrete "$MODEL" --tokenizer "$CODEC" --protocol 2 --max-tokens 48
    "${base[@]}" "${action[@]}" --script "$dir/scripts/$id.json")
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
  cmp -s "$out/plain/$id.txt" "$out/trace/$id.txt" || mismatch=1
  if [[ $(cat "$out/plain/$id.exit") == 0 ]]; then
    jq -Se . "$out/plain/$id.json" > "$out/plain/$id.normal"
    jq -Se "del(.turns[].question_reader_trace)" "$out/trace/$id.json" > "$out/trace/$id.normal"
    cmp -s "$out/plain/$id.normal" "$out/trace/$id.normal" || mismatch=1
  else
    cmp -s "$out/plain/$id.json" "$out/trace/$id.json" || mismatch=1
  fi
  if (( mismatch )); then
    printf "%s\n" "plain observer or fresh traced replay mismatch" > "$out/failures/$id"
  fi
' repeated-value "${base[@]}" "${extras[@]}" < "$out/dispatch.tsv"
date -u +%FT%T.%NZ > "$out/end.utc"
while IFS= read -r id; do
    code=$(cat "$out/trace/$id.exit")
    if [[ $code == 0 ]]; then
        jq -ce --arg id "$id" '{id:$id,exit:0,record:.}' "$out/trace/$id.json"
    else
        jq -nc --arg id "$id" --argjson code "$code" '{id:$id,exit:$code,record:null}'
    fi
done < "$dir/runtime-ids.txt" > "$out/rows.jsonl"
find "$out/failures" -type f -printf '%f\n' | LC_ALL=C sort > "$out/replay-mismatches.txt"
(cd "$out" && find . -type f ! -name raw.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256)
test ! -s "$out/replay-mismatches.txt"
jq -es 'all(.[]; .exit==0 and (.record.turns|length)==2)' "$out/rows.jsonl" >/dev/null
