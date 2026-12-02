#!/usr/bin/env bash
set -euo pipefail

recipe=$(cd "$(dirname "$0")" && pwd)
candidate=$(realpath "${1:?candidate executable}")
candidate_sha=${2:?candidate executable SHA-256}
out=$(realpath -m "${3:?new Wick preflight directory}")
archive=$(realpath "${4:-/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-homerelease-scope-archive}")
workers=${5:-1}
[[ $workers =~ ^[1-4]$ ]]
[[ $candidate_sha =~ ^[a-f0-9]{64}$ ]]
restored="$archive/restored"
signed="$restored/build/target/release/uor-chat"
panel="$restored/panel/frozen"
trace="$restored/raw"

printf '%s  %s\n' "$candidate_sha" "$candidate" | sha256sum --strict --quiet -c -
(
    cd "$archive"
    printf '%s\n' '940209fd8077571b5d5d7949a8ed3c8a1ea64e0a18339460b8865ef59cef9407  archive.sha256' |
        sha256sum --strict --quiet -c -
    awk '$2 == "files.sha256" {print}' archive.sha256 | sha256sum --strict --quiet -c -
)
verify_signed() (
    cd "$restored"
    awk -v path="$1" '$2 == path {print; found=1} END {if (!found) exit 1}' "$archive/files.sha256" |
        sha256sum --strict --quiet -c -
)
verify_signed build/target/release/uor-chat
verify_signed portable/model.d11
verify_signed portable/tokenizer.json
verify_signed panel/frozen/fresh/reference.json
verify_signed panel/frozen/regress/reference.json

mkdir "$out"
sha256sum "$candidate" "$signed" "$restored/portable/"{model.d11,tokenizer.json} \
    "$recipe/"{run-wick.sh,cases.tsv,verify.jq} > "$out/inputs.sha256"
date -u +%FT%T.%NZ > "$out/start.utc"

base=(--discrete "$restored/portable/model.d11" --tokenizer "$restored/portable/tokenizer.json"
    --protocol 2 --max-tokens 48 --question-reader-pair-agreement --question-reader-role
    --question-reader-cursor --question-reader-home-entry --question-reader-keep-opening)

while IFS=$'\t' read -r label group id action; do
    control="$out/$label"
    mkdir "$control"
    script="$panel/$group/scripts/$id.json"
    archived="$trace/$group-correct/trace/$id.json"
    verify_signed "panel/frozen/$group/scripts/$id.json"
    verify_signed "raw/$group-correct/trace/$id.json"
    jq -e --arg id "$id" 'map(select(.id == $id)) | if length==1 then .[0] else error("reference identity") end' \
        "$panel/$group/reference.json" > "$control/reference.json"
    sha256sum "$script" "$archived" "$panel/$group/reference.json" > "$control/inputs.sha256"

    common=("${base[@]}" --question-reader-home-action "$action" --script "$script")
    "$signed" "${common[@]}" --question-reader-trace > "$control/signed.json" 2> "$control/signed.stderr"
    cmp "$archived" "$control/signed.json"

    for early in native question declaration; do
        for late in native generated wrong-user; do
            printf '%s\t%s\n' "$early" "$late"
        done
    done > "$control/dispatch.tsv"
    xargs -P "$workers" -n2 bash -c '
        set -euo pipefail
        candidate=$1 control=$2 early=${@: -2:1} late=${@: -1}
        path="$control/$early-$late"
        args=("${@:3:$#-4}" --question-reader-job-anchor "$early" --question-reader-repeat-next "$late")
        "$candidate" "${args[@]}" > "$path.plain.json" 2> "$path.plain.stderr"
        "$candidate" "${args[@]}" --question-reader-trace > "$path.trace.json" 2> "$path.trace.stderr"
        "$candidate" "${args[@]}" --question-reader-trace > "$path.replay.json" 2> "$path.replay.stderr"
        cmp "$path.trace.json" "$path.replay.json"
        cmp "$path.trace.stderr" "$path.replay.stderr"
        jq -Se "del(.turns[].question_reader_trace)" "$path.trace.json" | cmp - <(jq -Se . "$path.plain.json")
    ' address-cross "$candidate" "$control" "${common[@]}" < "$control/dispatch.tsv"

    jq -es --arg case "$label" --slurpfile refs "$control/reference.json" \
        --slurpfile signed "$control/signed.json" -f "$recipe/verify.jq" "$control/"*.trace.json > "$control/check.json"
done < "$recipe/cases.tsv"

jq -es '.' "$out/"*/check.json > "$out/check.json"
date -u +%FT%T.%NZ > "$out/end.utc"
(cd "$out" && find . -type f ! -name preflight.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > preflight.sha256)
