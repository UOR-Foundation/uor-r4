#!/usr/bin/env bash
set -euo pipefail
umask 077
packet=$1
out=$2
grader=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
digest() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}
grade() {
    local name=$1 input=$2
    shift 2
    "$grader/grade.sh" "$packet" "$input" "$(digest "$input")" "$@" \
        > "$out/$name.json" 2> "$out/$name.log"
}
must_refuse() {
    local name=$1 reason=$2
    if grade "$name" "$out/$name.jsonl"; then
        printf 'unexpected accept: %s\n' "$name" >&2
        return 1
    fi
    test ! -s "$out/$name.json"
    rg -q "$reason" "$out/$name.log"
    jq -nc --arg control "$name" --arg reason "$reason" '{control:$control,refused:true,reason:$reason}'
}
for mode in pass early late bos; do
    jq -c --arg mode "$mode" -f "$grader/fixture.jq" "$packet/output/pairs.jsonl" > "$out/$mode.jsonl"
    grade "$mode" "$out/$mode.jsonl"
done
jq -e '
  .true_stop_exact == {num:177,den:177}
  and .genuine_pair_both == {num:164,den:164}
  and .distinct_continuation_first_match == {num:78,den:78}
  and .sham_elections_excluded_from_continuation.total == 13
  and .extra_continuation_history_uses == 86
' "$out/pass.json" > /dev/null
jq -e '
  .genuine_continuation_first_match == {num:0,den:164}
  and .genuine_continuation_elections.eos == 164
  and ([.verdicts[] | select(.continuation_first_kind == "early_eos")] | length) == 164
' "$out/early.json" > /dev/null
jq -e '
  .true_stop_exact == {num:0,den:177}
  and .release_elections.cap == 177
  and all(.verdicts[]; .conditional_first_wrong_kind == "late_or_missing_eos")
' "$out/late.json" > /dev/null
jq -e '.release_elections.invalid_bos == 177 and (.no_bos | not)' "$out/bos.json" > /dev/null
for mode in pass early late bos; do
    jq -c --arg control "$mode" 'del(.verdicts) + {control:$control,fixture_only:true}' "$out/$mode.json"
done
pass=$out/pass.jsonl
jq -c 'if input_line_number == 1 then .a.row.prefix += [18] else . end' "$pass" > "$out/bad-prefix.jsonl"
must_refuse bad-prefix 'GPU input differs from frozen pair'
jq -c 'if input_line_number == 1 then ., . else . end' "$pass" > "$out/duplicate.jsonl"
must_refuse duplicate 'unknown or duplicate GPU pair'
jq -c 'select(input_line_number != 1)' "$pass" > "$out/missing.jsonl"
must_refuse missing 'missing GPU pair'
jq -c 'if input_line_number == 1 then .a.native.eos_token = 3 else . end' "$pass" > "$out/wrong-eos-id.jsonl"
must_refuse wrong-eos-id 'wrong native EOS ID/stop'
jq -c 'if input_line_number == 1 then .a.native.stop_reason = "cap" else . end' "$pass" > "$out/wrong-stop.jsonl"
must_refuse wrong-stop 'wrong native EOS ID/stop'
jq -c 'if input_line_number == 1 then .a.native.emitted += [1] else . end' "$pass" > "$out/extra-election.jsonl"
must_refuse extra-election 'invalid native election/count'
jq -c 'if input_line_number == 1 then .a.native.emitted = [] else . end' "$pass" > "$out/zero-election.jsonl"
must_refuse zero-election 'invalid native election/count'
jq -c 'if input_line_number == 1 then .a.native.after.tokens_seen += 1 else . end' "$pass" > "$out/bad-state-count.jsonl"
must_refuse bad-state-count 'native state/count mismatch'
if [[ $# == 4 ]]; then
    grade stock-join "$pass" "$3" "$4"
    jq -ce '
      {control:"stock-join",fixture_only_for_conditional:true,
       joined:([.verdicts[] | select(.stock_joined)] | length),
       stock_first_wrong_by_offset:
        ([.verdicts[].stock_first_wrong_index] | group_by(.) | map({offset:.[0],count:length}))}
      | select(.joined == 177)
    ' "$out/stock-join.json"
fi
