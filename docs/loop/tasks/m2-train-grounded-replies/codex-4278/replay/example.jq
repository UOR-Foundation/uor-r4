# Run with --slurpfile correct CORRECT.jsonl on {id,exit,record} observations.
INDEX($correct[];.id) as $baseline |
. as $r|.record.turns[1] as $t|$baseline[$r.id].record.turns[1] as $expected |
$t.role_action_trace as $trace|$trace.bound_instruction as $bound|
{id:.id,user:$t.user,returned_text:$t.reply_text,returned_tokens:($t.reply_ids|length),stop:$t.stop,
  first_difference_from_correct_fields:(first(range(0;([$t.reply_ids,$expected.reply_ids]|map(length)|max)) as $i
    |select($t.reply_ids[$i]!=$expected.reply_ids[$i])|{token:($i+1),correct:$expected.reply_ids[$i],observed:$t.reply_ids[$i]})//null),
  field_status:$bound.status,actual_source:$bound.original_first_copy,first_verified:$bound.verified_first_copy,
  referenced:$bound.binding.referenced,release_choice:$bound.released_route,fallback:$trace.fallback,retries:$trace.retries,
  third_period:(first($trace.steps|to_entries[]|select(.value.before.completed==2 and .value.state.completed==3)
    |{output_token:(.key+1),source:.value.candidate.source,token_id:.value.candidate.token})//null)}
