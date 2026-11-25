#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?sealed panel root}")
setname=${2:?fresh, regress or historical}
bin=$(realpath "${3:?ordinary client}")
out=$(realpath -m "${4:?new raw output root}")
arm=${5:?anchor, native, wording, correct or swapped}

case "$setname" in fresh|regress|historical) ;; *) exit 2 ;; esac
dir="$panel/$setname"
case "$arm" in
    anchor|native) mode=none ;;
    wording) mode=wording ;;
    correct|swapped) mode=oracle ;;
    *) echo "Invalid home action arm: $arm" >&2; exit 2 ;;
esac
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
if [[ $arm == anchor ]]; then
    sha256sum --strict --quiet -c "$panel/anchor-executable.sha256"
    test "$bin" = "$(sed 's/.*  //' "$panel/anchor-executable.sha256")"
fi
mapfile -t fixed < <(sed 's/.*  //' "$panel/fixed.sha256")
base=(--question-reader-pair-agreement --question-reader-role --question-reader-cursor
    --question-reader-home-entry --question-reader-keep-opening)
mkdir "$out"
mkdir "$out"/{plain,trace,replay,failures}
sha256sum "$bin" "${fixed[1]}" "${fixed[2]}" "$dir/runtime-ids.txt" "$0" > "$out/runtime.sha256"
printf '%s\n' "$bin" "${base[@]}" > "$out/ablation.txt"
case "$mode" in
    wording)
        printf '%s\n' --question-reader-home-action wording >> "$out/ablation.txt"
        awk '{print $1 " wording"}' "$dir/runtime-ids.txt" > "$out/dispatch.tsv"
        ;;
    oracle)
        sha256sum "$panel/oracle/$setname.json" >> "$out/runtime.sha256"
        printf '%s\n' --question-reader-home-action "per-script $arm in dispatch.tsv" >> "$out/ablation.txt"
        jq -er --arg arm "$arm" '.[] | [.id, .[$arm]] | @tsv' "$panel/oracle/$setname.json" > "$out/dispatch.tsv"
        ;;
    none)
        awk '{print $1 " none"}' "$dir/runtime-ids.txt" > "$out/dispatch.tsv"
        ;;
esac
cmp "$dir/runtime-ids.txt" <(awk '{print $1}' "$out/dispatch.tsv")
date -u +%FT%T.%NZ > "$out/start.utc"
export out bin dir MODEL="${fixed[1]}" CODEC="${fixed[2]}"
xargs -P4 -n2 bash -c '
  set -euo pipefail
  id=${@: -2:1}
  value=${@: -1}
  base=("${@:1:$#-2}")
  action=()
  case "$value" in
    none) ;;
    wording|stop|repeat) action=(--question-reader-home-action "$value") ;;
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
' home-release "${base[@]}" < "$out/dispatch.tsv"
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
