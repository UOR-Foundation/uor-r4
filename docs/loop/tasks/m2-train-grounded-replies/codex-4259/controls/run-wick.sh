#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$0")" && pwd)
run=$(realpath "${1:?built Wick study}")
output=$(realpath -m "${2:?new output directory}")
archive=$(realpath "${3:?parent archive}")
candidate="$run/binaries/development"
prior="$archive/restored"
(cd "$archive" && sha256sum --strict --quiet -c archive-identity.sha256)
(cd "$run" && sha256sum --strict --quiet -c build.sha256)
mkdir "$output"
date -u +%FT%T.%NZ > "$output/start.utc"
base=(--discrete "$prior/portable/model.d11" --tokenizer "$prior/portable/tokenizer.json"
    --protocol 2 --max-tokens 48 --question-reader-pair-agreement --question-reader-role
    --question-reader-cursor --question-reader-home-entry --question-reader-keep-opening
    --question-reader-job-anchor question --question-reader-repeat-next generated)

while IFS=$'\t' read -r label group id second; do
    out="$output/$label"
    mkdir "$out"
    panel="$prior/panel/frozen"
    script="$panel/$group/scripts/$id.json"
    args=("${base[@]}" --question-reader-home-action "$second" --script "$script")
    sha256sum "$candidate" "$script" "$panel/$group/reference.json" "$prior/binaries/development" \
        "$src/verify.jq" "$src/cases.tsv" "$src/run-wick.sh" > "$out/inputs.sha256"
    "$prior/binaries/development" "${args[@]}" --question-reader-trace > "$out/signed.json"
    cmp "$out/signed.json" "$prior/raw/$group/question-generated/trace/$id.json"
    "$candidate" "${args[@]}" --question-reader-trace > "$out/baseline.json"
    cmp "$out/signed.json" "$out/baseline.json"
    jq -ce --arg id "$id" 'map(select(.id==$id))|if length==1 then .[0] else error("case identity") end' \
        "$panel/$group/reference.json" > "$out/reference.json"

    for value in native original rival; do
        for action in native stop home; do
            prefix="$out/$value-$action"
            flags=(--question-reader-repeat-value "$value" --question-reader-third-release "$action")
            "$candidate" "${args[@]}" "${flags[@]}" > "$prefix.plain.json" 2> "$prefix.plain.stderr"
            "$candidate" "${args[@]}" "${flags[@]}" --question-reader-trace > "$prefix.trace.json" 2> "$prefix.trace.stderr"
            "$candidate" "${args[@]}" "${flags[@]}" --question-reader-trace > "$prefix.replay.json" 2> "$prefix.replay.stderr"
            cmp "$prefix.trace.json" "$prefix.replay.json"
            cmp "$prefix.trace.stderr" "$prefix.replay.stderr"
            jq -Se 'del(.turns[].question_reader_trace)' "$prefix.trace.json" | cmp - <(jq -Se . "$prefix.plain.json")
        done
    done
    (cd "$out" && jq -en --arg action "$second" --slurpfile reference reference.json \
        --slurpfile signed signed.json -f "$src/verify.jq" ./*.trace.json) > "$out/verdict.json"
done < "$src/cases.tsv"
jq -es 'if length==5 and all(.[];.pass) and (map(.positive)|add)>=2 then .
    else error("missing spent positive or negative opportunity") end' "$output"/*/verdict.json > "$output/check.json"
date -u +%FT%T.%NZ > "$output/end.utc"
(cd "$output" && find . -type f ! -name preflight.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > preflight.sha256)
