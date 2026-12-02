#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed predicate tuple writer}")
recipe=$(realpath "$(dirname "$0")")
last="$prior/finite"
base=finite-exactly-1-repeat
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
    "$last/$base.script.json" "$last/$base.transcript.json" "$last/original-row.json" \
    "$last/original-spans.json" "$last/finite-input.json" > inputs.sha256
jq -n -f "$recipe/finite-cases.jq" > cases.json
jq -c '.[]' cases.json | while IFS= read -r entry; do
    id=$(jq -r .id <<< "$entry")
    jq --argjson row "$entry" '
        "This check covers my job record. Provided the completed opening has exactly one sentence, include an additional sentence containing my work detail" as $old |
        if (.turns[1].user | contains($old)) then
            .turns[1].user |= sub($old; $row.text)
        else error("literal old qualifier and body absent") end' "$last/$base.script.json" > "$id.script.json"
    "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
        --script "$id.script.json" > "$id.transcript.json" 2> "$id.stock.stderr"
    test ! -s "$id.stock.stderr"
    jq -e --arg id "$id" --slurpfile reference "$last/$base.transcript.json" \
        --slurpfile original "$last/original-row.json" --slurpfile spans "$last/original-spans.json" '
        .turns as $turns | $original[0] as $orig | $spans[0] as $addr |
        ($addr.home_period_at + 1) as $prefix |
        if .completed_turns == 2 and $addr.job_period_at < $addr.home_period_at and
            $turns[0] == $reference[0].turns[0] and
            $turns[1].prompt_ids[:$prefix] == $orig.prompt[:$prefix] and
            $addr.job_entry_start == $orig.job_entry_start and $addr.home_entry_start == $orig.home_entry_start
        then $orig | .id=$id | .prompt=$turns[1].prompt_ids | .ordinary_reply=$turns[1].reply_ids
        else error("finite fixture changed stock history or source addresses") end' \
        "$id.transcript.json" > "$id.row.json"
    jq -e --argjson case "$entry" --slurpfile pieces "$pieces" \
        -f "$recipe/finite-addresses.jq" "$id.row.json" > "$id.addresses.json"
done
jq -s '{job_form:1223,home_form:1553,rows:.}' ./*.row.json > input.json
jq -cs '.[] | {id} + .correct' ./*.addresses.json > correct-addresses.jsonl
jq -cs '.[] | {id} + .wrong' ./*.addresses.json > wrong-addresses.jsonl
run_arm() {
    local label=$1 executable=$2 policy=$3
    shift 3
    "$executable" "$artifact" "$policy" both input.json "$@" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run_arm prior "$previous" pending-opening-tuple
run_arm baseline "$binary" pending-opening-tuple
cmp prior.json baseline.json
run_arm owner "$binary" pending-opening-owner
run_arm supply "$binary" pending-opening-addressed correct-addresses.jsonl
run_arm both "$binary" pending-opening-owner-addressed correct-addresses.jsonl
run_arm wrong "$binary" pending-opening-addressed wrong-addresses.jsonl
run_arm owner_wrong "$binary" pending-opening-owner-addressed wrong-addresses.jsonl

mkdir legacy
modes=(pending-scope-gate pending-opening-tuple pending-opening-eq-1 pending-opening-eq-2
       pending-opening-eq-3 pending-opening-ge-1 pending-opening-ge-2 pending-opening-ge-3)
for mode in "${modes[@]}"; do
    "$binary" "$artifact" "$mode" both "$last/finite-input.json" \
        > "legacy/$mode.json" 2> "legacy/$mode.stderr"
    test ! -s "legacy/$mode.stderr"
    cmp "$last/$mode.json" "legacy/$mode.json"
done
printf '%s\n' "${modes[@]}" > legacy/equal-output.txt

mkdir negative
jq -c 'if input_line_number == 1 then . + {target:1} else . end' correct-addresses.jsonl > negative/target.jsonl
jq -c 'if input_line_number == 1 then del(.referent) else . end' correct-addresses.jsonl > negative/missing-field.jsonl
jq -c 'if input_line_number == 1 then .relation = null else . end' correct-addresses.jsonl > negative/mixed-null.jsonl
jq -c 'if input_line_number == 1 then .referent.end = 9999 else . end' correct-addresses.jsonl > negative/out-of-bounds.jsonl
jq -c 'if input_line_number == 1 then .id = "wrong-id" else . end' correct-addresses.jsonl > negative/wrong-id.jsonl
for bad in negative/*.jsonl; do
    if "$binary" "$artifact" pending-opening-addressed both input.json "$bad" > "$bad.stdout" 2> "$bad.stderr"; then
        printf 'invalid sidecar accepted: %s\n' "$bad" >&2
        exit 1
    fi
    test ! -s "$bad.stdout"
    test -s "$bad.stderr"
done
if "$binary" "$artifact" pending-opening-addressed both input.json > negative/absent.stdout 2> negative/absent.stderr; then
    printf 'addressed policy accepted no sidecar\n' >&2
    exit 1
fi
test ! -s negative/absent.stdout
test -s negative/absent.stderr
jq -e -s --slurpfile cases cases.json --slurpfile pieces "$pieces" --slurpfile correct correct-addresses.jsonl \
    -f "$recipe/verify-finite.jq" baseline.json owner.json supply.json both.json wrong.json owner_wrong.json > finite-check.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
sha256sum -c --quiet finite.sha256 inputs.sha256
