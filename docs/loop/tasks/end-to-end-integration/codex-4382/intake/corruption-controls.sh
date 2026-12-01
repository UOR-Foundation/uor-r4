#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick && $# == 3 ]] ||
    { echo 'usage: corruption-controls.sh BUILT_INTAKE COMPLETED_RUN FRESH_CONTROL_DIRECTORY' >&2; exit 64; }
binary=$(realpath -e "$1")
run=$(realpath -e "$2")
out=$(realpath -m "$3")
runs=/mnt/plexpool/uor-r4-corpus/runs
[[ "$run" == "$runs/20261128-codex-4382."* && "$out" == "$runs/20261128-codex-4382."* ]]
weights=$runs/20261128-codex-matched-human-weights/zero/intake
tokenizer=$runs/20261128-codex-grounded-opposed-replication/intake/inputs/tokenizer.json
test -s "$run/COMPLETE"
(cd "$run" && sha256sum --strict --status -c INPUT-ONLY.sha256)
mkdir "$out"
cd "$out"
original_pin=$(sha256sum "$run/candidates.jsonl" | cut -d' ' -f1)

wrong_address() {
    jq -c '
        if .id==1 then
            ([.turns[0].occurrences[]] | group_by(.id) | map(select(length>1)) | first) as $repeat
            | if $repeat==null then error("missing same-ID alternate address") else . end
            | .turns[0].occurrences |= map(if .absolute==$repeat[0].absolute then $repeat[1] else . end)
        else . end
    ' "$run/candidates.jsonl"
}
wrong_role() {
    jq -c 'if .id==1 then .turns[0].role="earlier_assistant" else . end' "$run/candidates.jsonl"
}
reject() {
    local name=$1 roles=$2 candidate=$3 candidate_pin=$4 tape=$5 message=$6
    if "$binary" grade "$tokenizer" "$roles" "$candidate" "$candidate_pin" "$tape" \
        "$weights/role-and-source.jsonl" "$out/$name.grade.jsonl" > "$name.stdout" 2> "$name.stderr"; then
        echo "corrupt control was accepted: $name" >&2
        exit 1
    fi
    test ! -e "$out/$name.grade.jsonl"
    grep -Fq "$message" "$name.stderr"
    printf '%s\trefused\n' "$name"
}
for case in wrong_address wrong_role; do
    "$case" > "$case.jsonl"
    altered_pin=$(sha256sum "$case.jsonl" | cut -d' ' -f1)
    test "$original_pin" != "$altered_pin"
    reject "$case" "$run/input-only" "$case.jsonl" "$altered_pin" "$weights/train.jsonl" 'role/prefix/inventory mismatch row 1'
done
cp -a -- "$run/input-only" altered-roles
jq -c '.[-1].content += " Another question?"' "$run/input-only/0001.messages.json" > altered-roles/0001.messages.json
reject changed_question altered-roles "$run/candidates.jsonl" "$original_pin" "$weights/train.jsonl" 'role/prefix/inventory mismatch row 1'
jq -c 'if .id==1 then .prefix[1] += 1 else . end' "$weights/train.jsonl" > changed-tape.jsonl
reject changed_prefix "$run/input-only" "$run/candidates.jsonl" "$original_pin" changed-tape.jsonl 'identity mismatch'
