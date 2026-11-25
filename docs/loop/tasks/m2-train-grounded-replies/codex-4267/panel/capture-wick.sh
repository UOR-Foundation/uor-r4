#!/usr/bin/env bash
set -euo pipefail
panel=$(realpath "${1:?frozen panel}")
cohort=${2:?held, regress, or stops}
binary=$(realpath "${3:?ordinary uor-chat executable}")
model=$(realpath "${4:?sealed D11 artifact}")
tokenizer=$(realpath "${5:?bound tokenizer}")
out=$(realpath -m "${6:?new capture directory}")
workers=${UOR_ROLE_ACTION_WORKERS:-4}
case "$cohort" in held|regress|stops) ;; *) exit 2 ;; esac
case "$workers" in 1|2|3|4) ;; *) exit 2 ;; esac
test "$#" -eq 6
cd "$panel"
sha256sum --strict --quiet -c freeze.sha256
dir="$panel/$cohort"
test -s "$dir/runtime-ids.txt"
if rg -q -v '^((prior|current)-)?[0-9a-f]{64}$' "$dir/runtime-ids.txt"; then
    exit 2
fi
mkdir "$out"
mkdir "$out"/{plain,trace,replay,failures}
sha256sum "$binary" "$model" "$tokenizer" "$dir/runtime-ids.txt" "$0" > "$out/dispatch.sha256"
printf 'artifact_bytes\t%s\ntokenizer_bytes\t%s\nworkers\t%s\n' \
    "$(stat -c %s "$model")" "$(stat -c %s "$tokenizer")" "$workers" > "$out/dispatch-cost.tsv"
printf '%s\n' "$binary" --discrete "$model" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
    '--script (individual literal user script)' > "$out/args.txt"
head -n 4 "$dir/runtime-ids.txt" > "$out/replay-ids.txt"
date -u +%FT%T.%NZ > "$out/start.utc"
export binary model tokenizer dir out
xargs -P"$workers" -n1 bash -c '
    set -euo pipefail
    id=$1
    args=(--discrete "$model" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48
        --script "$dir/scripts/$id.json")
    for mode in plain trace replay; do
        if [[ $mode == replay ]] && ! rg -qx -F -- "$id" "$out/replay-ids.txt"; then
            continue
        fi
        flags=()
        if [[ $mode != plain ]]; then flags=(--question-reader-trace); fi
        base="$out/$mode/$id"
        code=0
        /usr/bin/time -f "%e\t%U\t%S\t%M" -o "$base.resources" \
            "$binary" "${args[@]}" "${flags[@]}" > "$base.json" 2> "$base.stderr" || code=$?
        printf "%s\n" "$code" > "$base.exit"
    done
    plain="$out/plain/$id"
    traced="$out/trace/$id"
    replay="$out/replay/$id"
    if [[ $(cat "$plain.exit") != 0 || $(cat "$traced.exit") != 0 ]]; then
        printf "%s\n" "ordinary process failed" > "$out/failures/$id"
    elif ! cmp -s "$plain.stderr" "$traced.stderr" ||
        ! cmp -s <(jq -S . "$plain.json") \
                 <(jq -S "del(.turns[].question_reader_trace,.turns[].role_action_trace)" "$traced.json"); then
        printf "%s\n" "plain and traced outputs diverged" > "$out/failures/$id"
    elif [[ -f "$replay.exit" ]] &&
        { ! cmp -s "$traced.exit" "$replay.exit" || ! cmp -s "$traced.json" "$replay.json" ||
          ! cmp -s "$traced.stderr" "$replay.stderr"; }; then
        printf "%s\n" "traced replay diverged" > "$out/failures/$id"
    fi
' ordinary-uor-chat < "$dir/runtime-ids.txt"
date -u +%FT%T.%NZ > "$out/end.utc"
while IFS= read -r id; do
    code=$(cat "$out/trace/$id.exit")
    if [[ $code == 0 ]]; then
        jq -ce --arg id "$id" '{id:$id,exit:0,record:.}' "$out/trace/$id.json"
    else
        jq -nc --arg id "$id" --argjson code "$code" '{id:$id,exit:$code,record:null}'
    fi
done < "$dir/runtime-ids.txt" > "$out/rows.jsonl"
find "$out/failures" -type f -printf '%f\n' | LC_ALL=C sort > "$out/failure-ids.txt"
(cd "$out" && find . -type f ! -name raw.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256)
test ! -s "$out/failure-ids.txt"
