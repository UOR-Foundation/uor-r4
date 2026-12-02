#!/usr/bin/env bash
set -euo pipefail

prior=$(realpath "${1:?sealed third-job-action run}")
candidate=$(realpath "${2:?new ordinary uor-chat executable}")
output=$(realpath "${3:?separate output directory}")
test "$(findmnt -n -o FSTYPE --target "$output")" = zfs
capture="$prior/capture"
cd "$capture"
sha256sum -c --quiet --strict frozen-inputs.sha256 script-files.sha256
mapfile -t fixed < <(sed 's/.*  //' frozen-inputs.sha256)
export STOCK="${fixed[0]}" ARTIFACT="${fixed[1]}" TOKENIZER="${fixed[2]}" CANDIDATE="$candidate" CAPTURE="$capture"
cd "$output"
mkdir stock stock-traced candidate candidate-replay
sha256sum "$STOCK" "$CANDIDATE" "$ARTIFACT" "$TOKENIZER" > inputs.sha256

jq -r '.[].id' "$capture/primary/manifest.json" |
    xargs -P8 -I '{}' bash -c '
        set -euo pipefail
        id=$1
        script="$CAPTURE/primary/scripts/$id.json"
        args=(--discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48 --script "$script")
        "$CANDIDATE" "${args[@]}" > "stock/$id.json" 2> "stock/$id.txt"
        cmp "$CAPTURE/primary/transcripts/$id.json" "stock/$id.json"
        cmp "$CAPTURE/primary/stderr/$id.txt" "stock/$id.txt"
        "$CANDIDATE" "${args[@]}" --question-reader-trace > "stock-traced/$id.json" 2> "stock-traced/$id.txt"
        cmp <(jq -S . "stock/$id.json") <(jq -S "del(.turns[].question_reader_trace)" "stock-traced/$id.json")
        candidate=(--question-reader-pair-agreement --question-reader-trace)
        "$CANDIDATE" "${args[@]}" "${candidate[@]}" > "candidate/$id.json" 2> "candidate/$id.txt"
        "$CANDIDATE" "${args[@]}" "${candidate[@]}" > "candidate-replay/$id.json" 2> "candidate-replay/$id.txt"
        cmp "candidate/$id.json" "candidate-replay/$id.json"
        cmp "candidate/$id.txt" "candidate-replay/$id.txt"
    ' replay '{}'

recipe=$(realpath "$(dirname "${BASH_SOURCE[0]}")")/summarize.jq
jq -n -f "$recipe" --slurpfile reference "$capture/primary/reference.json" \
    --slurpfile baseline <(jq -c 'del(.turns[0].question_reader_trace) | .row_id = (input_filename | split("/") | last | rtrimstr(".json"))' stock-traced/*.json) \
    --slurpfile candidate <(jq -c 'del(.turns[0].question_reader_trace) | .row_id = (input_filename | split("/") | last | rtrimstr(".json"))' candidate/*.json) \
    > summary.json
find stock stock-traced candidate candidate-replay -type f -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256
