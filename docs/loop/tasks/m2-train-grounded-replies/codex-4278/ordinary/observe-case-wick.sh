#!/usr/bin/env bash
set -euo pipefail
arm=$1 cohort=$2 fold=$3 id=$4 model=$5 sidecar=$6 field=$7 plain=$8
lane="$out/$arm/$cohort"
args=(--discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48
    --script "$frozen_panel/$cohort/scripts/$id.json")
if [[ $field != - ]]; then
    derived="$lane/trace/$id.sidecar.json"
    # Remove the held field from the wire file so only the other two can
    # influence learned field inference.
    jq -ce --arg field "$field" '
        .learned_field=$field |
        if $field=="scope" then del(.affirmed,.excluded,.referenced)
        elif $field=="first_role" then del(.first_role)
        elif $field=="pending" then del(.pending)
        else error("unsupported learned field") end' "$sidecar" > "$derived"
    sidecar=$derived
fi
if [[ $sidecar != - ]]; then args+=(--instruction-state-file "$sidecar"); fi
for mode in trace plain; do
    flags=()
    if [[ $mode == trace ]]; then flags=(--question-reader-trace); fi
    if [[ $mode == plain && $plain == 0 ]]; then continue; fi
    path="$lane/$mode/$id"
    code=0
    /usr/bin/time -q -f '%e\t%U\t%S\t%M' -o "$path.time" \
        "$binary" "${args[@]}" "${flags[@]}" > "$path.json" 2> "$path.stderr" || code=$?
    printf '%s\n' "$code" > "$path.exit"
done
if [[ $plain == 1 ]]; then
    traced="$lane/trace/$id"
    visible="$lane/plain/$id"
    if [[ $(cat "$traced.exit") != 0 || $(cat "$visible.exit") != 0 ]] ||
       ! cmp -s "$traced.stderr" "$visible.stderr" ||
       ! cmp -s <(jq -S 'del(.turns[].role_action_trace,.turns[].question_reader_trace)' "$traced.json") \
                <(jq -S . "$visible.json"); then
        printf '%s %s/%s\n' "ordinary plain/trace divergence" "$arm" "$id" >&2
        exit 1
    fi
fi
