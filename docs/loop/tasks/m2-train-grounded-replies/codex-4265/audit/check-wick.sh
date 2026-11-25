#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?sealed panel}")
out=$(realpath -m "${2:?new output directory}")
mkdir "$out"
controls="$panel/grade-controls"
for name in good no_source rival early_eos lost_stop bogus_eos extra_eos false_claim stale_history; do
    code=0
    jq -nc --slurpfile refs "$controls/reference.json" -f "$recipe/readback.jq" "$controls/$name.jsonl" \
      > "$out/$name.jsonl" 2> "$out/$name.stderr" || code=$?
    case "$name" in
        bogus_eos|extra_eos|false_claim|stale_history) test "$code" -ne 0 ;;
        *) test "$code" -eq 0 && test "$(wc -l < "$out/$name.jsonl")" -eq 2 ;;
    esac
done
jq -c '.record.turns[1].role_action_trace.steps[0].before.completed=3' \
    "$controls/good.jsonl" > "$out/stale-before.jsonl"
if jq -nc --slurpfile refs "$controls/reference.json" -f "$recipe/readback.jq" \
       "$out/stale-before.jsonl" > "$out/stale-before.readback" 2> "$out/stale-before.stderr"; then
    exit 1
fi
rg -q 'writer predecessor differs' "$out/stale-before.stderr"
jq -c '.record.turns |= .[:1] | .record.completed_turns=0 |
       .record.turns[0].reply_ids |= .[:-1] | .record.turns[0].stop="reader_exhausted"' \
    "$controls/good.jsonl" > "$out/no-second-turn.jsonl"
jq -nc --slurpfile refs "$controls/reference.json" -f "$recipe/readback.jq" \
    "$out/no-second-turn.jsonl" > "$out/no-second-turn.readback"
jq -se 'length==2 and all(.[]; .turns==1 and (.exact|not) and .returned_steps==0 and
    .returned_wrong.reason=="no_second_turn" and .returned_wrong.offset==null)' \
    "$out/no-second-turn.readback" >/dev/null
jq -sen --slurpfile good "$out/good.jsonl" --slurpfile unbound "$out/no_source.jsonl" \
    --slurpfile rival "$out/rival.jsonl" --slurpfile short "$out/early_eos.jsonl" \
    --slurpfile retry "$out/lost_stop.jsonl" '
    {positive:all($good[];.exact and all(.spans[];.cursor_complete)),
     exact_without_copy:all($unbound[];.exact and all(.spans[];.physically_complete|not)),
     same_first_id_rival:($rival[1].exact and ($rival[1].spans[2].physically_complete|not)),
     early_eos:($short[1]|(.exact|not) and .returned_wrong.offset==.boundary.offset),
     retry_changed_stop:($retry[0]|.retries==1 and .first_exact and (.exact|not))}
     | if all(.[];.) then . else error(tostring) end' > "$out/checks.json"
(cd "$out" && sha256sum *.json *.jsonl *.stderr > controls.sha256)
