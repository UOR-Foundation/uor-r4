#!/usr/bin/env bash
set -euo pipefail
[[ $# == 5 ]] || { echo 'usage: grade.sh PROMPTS INTAKE ORIGINAL_TAPE ACTIVE_CHECKPOINT GPU_OUTPUT_DIR' >&2; exit 2; }
directory=$(cd -- "$(dirname -- "$0")" && pwd)
prompts=$1
intake=$2
tape=$3
checkpoint=$4
gpu=$5
original_roles_pin=f8fe9561f79dc41ffb6d9c52423ce215f533e7482aa48a833f391611b3656630
tape_pin=700c0bd3e78bd2dd8c0644d0abaea3e265538205eec20f69b9da0ccddca1ba92
tokenizer_pin=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
prompts_pin=f8c3a39301fb7d6ebfbe28e53e387d87cbac9a804f7ce32bd49ccb0f72b936c3
intake_pin=05a659266130bb7e720648d810463e98b688cd062a183b5a6514260b9acafd6e
active_pin=1f8196ad1e66feaa4a48df69fdb04cf94c1a25a267c85fa330a1e07519f9a7fb
cubin_pin=8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713
check_hash() {
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c
}
check_hash "$tape_pin" "$tape"
check_hash "$prompts_pin" "$prompts"
check_hash "$intake_pin" "$intake"
check_hash "$active_pin" "$checkpoint"
rows_pin=$(jq -er '.rows_sha256 | select(type == "string" and test("^[0-9a-f]{64}$"))' "$gpu/report.json")
check_hash "$rows_pin" "$gpu/rows.jsonl"
jq -e --arg prompts "$prompts_pin" --arg artifact "$active_pin" --arg cubin "$cubin_pin" '
    .input_sha256 == $prompts and .artifact_sha256 == $artifact and .cubin_sha256 == $cubin
' "$gpu/report.json" >/dev/null
jq -e --arg prompts "$prompts_pin" --arg roles "$original_roles_pin" --arg tape "$tape_pin" --arg tokenizer "$tokenizer_pin" '
    .prompts_sha256 == $prompts and .source_sha256 == $roles and .tape_sha256 == $tape and
    .tokenizer_sha256 == $tokenizer and .originals == 4 and .crosses == 4 and
    .first_question_controls_refused == 4
' "$intake" >/dev/null
permutation=$(od -An -v -j 60 -N 8192 -t u1 "$checkpoint" |
    jq -Rsc 'split(" ") | map(split("\n")[]) | map(select(length > 0) | tonumber) |
      . as $bytes | [range(0;8192;2) | $bytes[.] + 256*$bytes[.+1]]')
# Rehash each exact little-endian u16 prefix, independently of the reader and intake.
for index in {0..7}; do
    prefix_pin=$(jq -esr --argjson index "$index" '
      .[$index].prefix |
      if .[0] != 0 or any(.[1:][]; . < 1 or . >= 4096 or floor != .) then error("invalid prefix")
      else .[] as $id | [($id%256),($id/256|floor)][] | . as $byte |
        "0123456789abcdef" as $hex |
        ($byte/16|floor) as $high | ($byte%16) as $low |
        $hex[$high:$high+1] + $hex[$low:$low+1]
      end
    ' "$prompts" | xxd -r -p | sha256sum)
    jq -e --argjson index "$index" --arg pin "${prefix_pin%% *}" '
      .rows[$index].prefix_u16le_sha256 == $pin
    ' "$intake" >/dev/null
done
jq -es --slurpfile prompts "$prompts" --slurpfile tape "$tape" --slurpfile intake "$intake" \
    --slurpfile provenance "$gpu/report.json" --argjson perm "$permutation" \
    -f "$directory/grade.jq" "$gpu/rows.jsonl"
