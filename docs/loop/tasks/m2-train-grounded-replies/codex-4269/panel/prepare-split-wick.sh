#!/usr/bin/env bash
set -euo pipefail

recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?registered Wick panel directory}")
split=${2:?train or held}
out=$(realpath -m "${3:?new split directory}")
case "$split" in
    train) test "$#" -eq 3 ;;
    held) test "$#" -eq 4; models=$(realpath "${4:?frozen artifacts manifest}") ;;
    *) exit 2 ;;
esac
case "$out" in "$panel"/*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$panel")" = zfs

runs=$(dirname "$(dirname "$panel")")
portable="$runs/20261125-codex-repeated-value-release-archive/portable"
previous="$runs/20261125-codex-learned-role-action/panel/frozen-v2"
builder="$panel/builder"
generator="$builder/target/release/post-home-ordinary-capture"
model="$portable/model.d11"
tokenizer="$portable/tokenizer.json"
stock="$portable/signed-stock"
mkdir "$out"
cd "$out"
mkdir provenance
if [[ $split == held ]]; then
    (cd "$(dirname "$models")" && sha256sum --strict --quiet -c "$models")
    sha256sum "$models" > provenance/models-before-held.sha256
    cp "$models" provenance/held-models.sha256
fi
printf '%s  %s\n' \
    2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$model" \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
    1a73d3a2823f54161155514841b723d4544f272876d19e06a108024801b8dce9 "$stock" \
    cb4ff04cc8997d5f5651aa3477d105bcc6043674f35182c5c971a6871d1c9d6c "$previous/freeze.sha256" \
    > provenance/input.sha256
sha256sum --strict --quiet -c provenance/input.sha256
cmp "$recipe/targets.rs" "$builder/main.rs"
cp "$recipe/$split-design.json" provenance/design.json
sha256sum "$generator" "$builder"/{main.rs,Cargo.toml,Cargo.lock} > provenance/builder.sha256
"$generator" "$tokenizer" provenance/design.json "$split" .
jq -er '.[].id' "$split/reference.json" > "$split/runtime-ids.txt"

if [[ $split == train ]]; then
    jq -en --arg phase train --slurpfile train "$split/reference.json" \
        --argjson held null --argjson regress null --argjson stops null \
        -f "$recipe/validate.jq" > provenance/matched-train.json
    jq -n '{schema:"uor-r4.chat-script/1",turns:[{user:"Hello."}]}' > provenance/greeting.script.json
    args=(--discrete "$model" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48
        --script provenance/greeting.script.json)
    "$stock" "${args[@]}" > provenance/greeting.json 2> provenance/greeting.stderr
    "$stock" "${args[@]}" --question-reader-trace > provenance/greeting.trace.json 2> provenance/greeting.trace.stderr
    cmp provenance/greeting.stderr provenance/greeting.trace.stderr
    cmp <(jq -S . provenance/greeting.json) \
        <(jq -S 'del(.turns[].question_reader_trace)' provenance/greeting.trace.json)
    jq -e '.requested_turns==1 and .completed_turns==1 and (.turns|length)==1
       and .turns[0].stop=="eos" and .turns[0].reply_ids[-1]==1
       and .turns[0].question_reader_trace.selection=="saved"
       and ([.turns[0].question_reader_trace.first[].words[22]]==.turns[0].reply_ids)' \
       provenance/greeting.trace.json > provenance/greeting.check
    cmp provenance/greeting.json "$previous/provenance/greeting.plain.json"
    jq -ce --slurpfile greeting provenance/greeting.json '
      $greeting[0].turns[0] as $anchor |
      ($anchor.prompt_ids+$anchor.reply_ids) as $history |
      ($history|length) as $base |
      .[] | if .first_prompt!=$anchor.prompt_ids or .turns[0]!=$anchor.user
        then error("greeting frame mismatch") else . end |
      .+{prompt:.turns[1],prompt_ids:($history+.second_suffix),
         user_start:($base+4),user_end:($base+(.second_suffix|length)-6),
         first:(.first//null),remaining:(.remaining//null),
         pair:(.pair//null),role_pair:(.role_pair//null),admission_pair:(.admission_pair//null)} |
      .fact_spans |= map(.+{source:($base+.source_start),period:($base+.source_period),
                            rival:($base+.rival_offset)}) |
      .units |= map(.+{source:($base+.source_start),period:($base+.source_period),
                       rival:($base+.rival_offset)})' "$split/reference.json" > "$split/teacher.jsonl"
    chmod a-w "$split/teacher.jsonl"
    sha256sum "$split/teacher.jsonl" > "$split/teacher.sha256"
else
    jq -en --arg phase held --slurpfile held "$split/reference.json" \
        --argjson train null --argjson regress null --argjson stops null \
        -f "$recipe/validate.jq" > provenance/matched-held.json
    sha256sum --strict --quiet -c provenance/models-before-held.sha256
    (cd "$(dirname "$models")" && sha256sum --strict --quiet -c "$models")
fi
date -u +%FT%T.%NZ > provenance/prepared.utc
find . -type f ! -name split.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > split.sha256
sha256sum --strict --quiet -c split.sha256
sha256sum split.sha256
