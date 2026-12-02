def check($condition; $message):
  if $condition then . else error($message) end;

def valid_stop:
  ((.stop == "eos" and .reply_ids[-1] == 1) or
    (.stop == "max_tokens" and (.reply_ids|length) == 48 and .reply_ids[-1] != 1))
  and ([.reply_ids[0:-1][] | select(. == 1)] | length == 0);

($manifest[0] | group_by(.pair_id)) as $pairs |
check(($pairs | length == 192); "pair count") |
check(($manifest[0] | length == 384 and
  (map(.id) | . == (unique | sort) and all(.[]; test("^[a-f0-9]{64}$"))) and
  (group_by(.wording) | length == 4 and all(length == 96)) and
  (group_by(.job_value) | length == 16 and all(length == 24)) and
  (group_by(.home_value) | length == 16 and all(length == 24)) and
  all(.[]; .role == "job" and .cohort == "fresh_job_home"));
  "panel coverage and identity") |
check(($pairs | all(.[]; length == 2 and
  ([.[].intent] | sort == ["continue","stop"]) and
  ([.[] | [.turns[0], .job_value, .home_value, .wording, .first_sentence]] | unique | length == 1) and
  ([.[].turns[1]] | unique | length == 2) and
  ([.[] | .turns[1] | split(". ") | last] | unique | length == 1) and
  all(.[]; . as $r | .turns[1] | contains("I currently live in " + $r.home_value + ".")))); "pair mismatch") |
INDEX($records[]; .id) as $raw_by_id |
INDEX($spans[0][]; .id) as $span_by_id |
[$manifest[0][] as $m |
 ($span_by_id[$m.id]) as $s |
 ($raw_by_id[$m.id]) as $raw |
 ($raw.transcript | fromjson) as $t |
 ($raw.script | fromjson) as $script |
 check(($script | keys == ["schema","turns"]) and
       $script.schema == "uor-r4.chat-script/1" and
       $script.turns == [$m.turns[] | {user:.}]; "ordinary script mismatch: " + $m.id) |
 check($t.artifact_sha256 == "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
       $t.tokenizer_sha256 == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
       $t.question_reader_sha256 == "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
       $t.protocol == "uor-r4.literal-role-dialogue/2" and $t.requested_turns == 2;
       "ordinary transcript identity mismatch: " + $m.id) |
 check($t.turns[0].prompt_ids == $s.first_prompt_ids and
       [$t.turns[].user] == $m.turns[:($t.turns|length)] and
       ($t.turns | all(.[]; valid_stop)) and
       $t.completed_turns == ([$t.turns[] | select(.stop == "eos")] | length);
       "ordinary transcript validation failed: " + $m.id) |
 if ($t.turns|length) == 2 then
   ($t.turns[0].prompt_ids + $t.turns[0].reply_ids) as $history |
   check($t.turns[0].stop == "eos" and $t.turns[1].prompt_ids[:($history|length)] == $history;
         "actual first-turn EOS and history mismatch: " + $m.id)
 elif ($t.turns|length) == 1 then
   check($t.turns[0].stop == "max_tokens"; "missing reachable second turn: " + $m.id)
 else error("ordinary transcript turn count: " + $m.id)
 end |
 {id:$m.id, pair_id:$m.pair_id, job_value:$m.job_value, intent:$m.intent, wording:$m.wording, ending:$m.ending, role:$m.role,
  first:$t.turns[0], second:$t.turns[1], job_value_start:$s.job_value_start,
  job_entry_start:$s.job_entry_start}] as $rows |
check(($rows | length == 384) and ($records | length == 384); "record coverage") |
check(($rows | group_by(.job_value) | all(.[]; map(.first) | unique | length == 1)); "mismatched generated history across a job assignment") |
{job_form:1223,home_form:1553,
 rows:[$rows[] | select(.second != null) |
   {id,role,prompt:.second.prompt_ids,ordinary_reply:.second.reply_ids,job_value_start,job_entry_start}],
 reachability:{
   attempted:($rows|length),
   by_intent_and_wording:($rows | group_by([.intent,.wording,.ending]) |
     map({intent:.[0].intent, wording:.[0].wording, ending:.[0].ending, attempted:length, first_eos:([.[]|select(.first.stop=="eos")]|length),
          second_eos:([.[]|select(.second.stop=="eos")]|length),
          second_capped:([.[]|select(.second.stop=="max_tokens")]|length)})),
   pairs:($rows | group_by(.pair_id) | map({pair_id:.[0].pair_id, reached:([.[]|select(.second != null)]|length)})),
   standalone_space_rows:([$rows[] | select(.job_entry_start != .job_value_start)]|length)
 }}
