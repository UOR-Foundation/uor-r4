#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed opening owner writer}")
recipe=$(realpath "$(dirname "$0")")
last="$prior/finite"
base=finite-familiar-exactly-1-prefix
binary="$writer/target/release/direct-retry-writer"
previous="$prior/target/release/direct-retry-writer"
(cd "$last" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mapfile -t frozen < <(cut -c67- "$last/inputs.sha256")
stock=${frozen[0]}
artifact=${frozen[1]}
tokenizer=${frozen[2]}
pieces=${frozen[3]}
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$stock" "$artifact" "$tokenizer" "$pieces" "$binary" "$previous" \
    "$last/$base.script.json" "$last/$base.transcript.json" "$last/$base.row.json" \
    "$last/input.json" "$last/correct-addresses.jsonl" "$last/wrong-addresses.jsonl" > inputs.sha256
jq -n -f "$recipe/finite-cases.jq" > cases.json
jq -c '.[]' cases.json | while IFS= read -r entry; do
    id=$(jq -r .id <<< "$entry")
    jq --argjson row "$entry" '
        "Notes: opening, exactly. Provided the completed opening has exactly one sentence, repeat the job sentence" as $old |
        if (.turns[1].user | contains($old)) then
            .turns[1].user |= sub($old; $row.text)
        else error("finite seed text absent") end' "$last/$base.script.json" > "$id.script.json"
    "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
        --script "$id.script.json" > "$id.transcript.json" 2> "$id.stock.stderr"
    test ! -s "$id.stock.stderr"
    jq -e --arg id "$id" --slurpfile reference "$last/$base.transcript.json" \
        --slurpfile original "$last/$base.row.json" '
        .turns as $turns | $original[0] as $orig |
        if .completed_turns == 2 and $turns[0] == $reference[0].turns[0] and
            $turns[1].prompt_ids[:90] == $orig.prompt[:90] and $orig.prompt[18] == $orig.prompt[89]
        then $orig | .id=$id | .prompt=$turns[1].prompt_ids | .ordinary_reply=$turns[1].reply_ids
        else error("finite fixture changed stock history or source addresses") end' \
        "$id.transcript.json" > "$id.row.json"
    jq -e --argjson case "$entry" --slurpfile pieces "$pieces" \
        -f "$recipe/finite-addresses.jq" "$id.row.json" > "$id.addresses.json"
done
jq -s '{job_form:1223,home_form:1553,rows:.}' ./*.row.json > input.json
run_arm() {
    local label=$1 executable=$2 policy=$3 packet=$4
    shift 4
    "$executable" "$artifact" "$policy" both "$packet" "$@" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run_arm prior "$previous" pending-opening-owner input.json
run_arm baseline "$binary" pending-opening-owner input.json
cmp prior.json baseline.json
run_arm unique "$binary" pending-opening-owner-unique input.json
jq -e -s --slurpfile cases cases.json --slurpfile coordinates <(jq -c . ./*.addresses.json) \
    -f "$recipe/verify-finite.jq" baseline.json unique.json > finite-check.json

mkdir legacy
compare_legacy() {
    local label=$1 policy=$2
    shift 2
    run_arm "legacy/$label.prior" "$previous" "$policy" "$last/input.json" "$@"
    run_arm "legacy/$label.candidate" "$binary" "$policy" "$last/input.json" "$@"
    cmp "legacy/$label.prior.json" "legacy/$label.candidate.json"
    printf '%s\n' "$label" >> legacy/equal-output.txt
}
for mode in pending-scope-gate pending-scope-permit pending-scope-withhold pending-opening-tuple \
    pending-opening-owner pending-opening-eq-{1,2,3} pending-opening-ge-{1,2,3}; do
    compare_legacy "$mode" "$mode"
done
for mode in pending-opening-addressed pending-opening-owner-addressed; do
    for sidecar in correct wrong; do
        compare_legacy "$mode-$sidecar" "$mode" "$last/$sidecar-addresses.jsonl"
    done
done
cmp "$last/owner.json" legacy/pending-opening-owner.candidate.json
cmp "$last/both.json" legacy/pending-opening-owner-addressed-correct.candidate.json
cmp "$last/owner_wrong.json" legacy/pending-opening-owner-addressed-wrong.candidate.json

if "$binary" "$artifact" pending-opening-owner-unique both "$last/input.json" "$last/correct-addresses.jsonl" \
    > unexpected-sidecar.stdout 2> unexpected-sidecar.stderr; then
    printf 'unique policy accepted an address sidecar\n' >&2
    exit 1
fi
test ! -s unexpected-sidecar.stdout
test -s unexpected-sidecar.stderr
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
sha256sum -c --quiet finite.sha256 inputs.sha256
