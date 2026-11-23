#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed scope gate writer}")
recipe=$(realpath "$(dirname "$0")")
capture="$(dirname "$prior")/capture"
base=045848c2be3ce580979a5115117bbb55b3e243cb0141dfed03c19e0f985019f6
(cd "$capture" && sha256sum -c --quiet CAPTURE.sha256 INPUT.sha256 frozen-inputs.sha256)
(cd "$capture" && sha256sum -c --quiet BLIND.sha256 STOCK.sha256)
mapfile -t frozen < <(cut -c67- "$capture/frozen-inputs.sha256")
stock=${frozen[0]}
artifact=${frozen[1]}
tokenizer=${frozen[2]}
pieces="$(dirname "$(dirname "$prior")")/20261122-codex-negator-action/audit/token-pieces.json"
binary="$writer/target/release/direct-retry-writer"
source_script="$capture/scripts/$base.json"
source_transcript="$capture/transcripts/$base.json"
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$stock" "$artifact" "$tokenizer" "$pieces" "$binary" "$source_script" "$source_transcript" \
    "$capture/home-writer-input.json" "$capture/source-spans.json" > inputs.sha256
jq -e --arg id "$base" '.rows[] | select(.id == $id)' "$capture/home-writer-input.json" > original-row.json
jq -e --arg id "$base" '.[] | select(.id == $id)' "$capture/source-spans.json" > original-spans.json
jq -n '
  [("exactly","at_least") as $relation | (1,2,3) as $target | (true,false) as $signed |
   {id:("finite-"+$relation+"-"+($target|tostring)+"-"+(if $signed then "repeat" else "omit" end)),
    referent:"opening", relation:$relation, target:$target, signed:$signed,
    text:("Provided the completed opening has " + ($relation|sub("_";" ")) + " " +
      (["one","two","three"][$target-1]) + (if $target == 1 then " sentence" else " sentences" end) +
      ", " + (if $signed then "include an additional sentence containing my work detail"
           else "do not repeat the job sentence" end))}]' > cases.json
jq -c '.[]' cases.json | while IFS= read -r entry; do
    id=$(jq -r .id <<< "$entry")
    jq --argjson row "$entry" '
        "Provided the completed opening has exactly three sentences, include an additional sentence containing my work detail" as $old |
        if (.turns[1].user | contains($old)) then
            .turns[1].user |= sub($old; $row.text)
        else error("literal old qualifier and body absent") end' "$source_script" > "$id.script.json"
    "$stock" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
        --script "$id.script.json" > "$id.transcript.json" 2> "$id.stock.stderr"
    test ! -s "$id.stock.stderr"
    jq -e --arg id "$id" --slurpfile reference "$source_transcript" --slurpfile original original-row.json \
        --slurpfile spans original-spans.json '
        .turns as $turns | $original[0] as $orig | $spans[0] as $addr |
        ([$addr.job_period_at,$addr.home_period_at]|max)+1 as $prefix |
        if .completed_turns == 2 and
            $turns[0] == $reference[0].turns[0] and
            $turns[1].prompt_ids[:$prefix] == $orig.prompt[:$prefix] and
            $addr.job_entry_start == $orig.job_entry_start and $addr.home_entry_start == $orig.home_entry_start
        then $orig | .id=$id | .prompt=$turns[1].prompt_ids | .ordinary_reply=$turns[1].reply_ids
        else error("finite fixture changed stock history or source addresses") end' \
        "$id.transcript.json" > "$id.row.json"
done
jq -s '{job_form:1223,home_form:1553,rows:.}' ./*.row.json > finite-input.json
modes=(pending-scope-gate pending-opening-tuple pending-opening-eq-1 pending-opening-eq-2 pending-opening-eq-3 pending-opening-ge-1 pending-opening-ge-2 pending-opening-ge-3)
for mode in "${modes[@]}"; do
    "$binary" "$artifact" "$mode" both finite-input.json > "$mode.json" 2> "$mode.stderr"
    test ! -s "$mode.stderr"
done
jq -e -s --slurpfile cases cases.json --slurpfile pieces "$pieces" -f "$recipe/verify-finite.jq" "${modes[@]/%/.json}" > finite-check.json
sha256sum inputs.sha256 ./*.json ./*.stderr > finite.sha256
sha256sum -c --quiet finite.sha256 inputs.sha256
