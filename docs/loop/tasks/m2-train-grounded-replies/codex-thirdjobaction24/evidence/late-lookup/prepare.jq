def require($ok; $reason): if $ok then . else error($reason) end;
def at($r;$trace;$pass;$label;$index;$needed):
  $pass.steps[$index] as $step |
  require($step.index==$index and $step.raw[22]==$pass.reply[$index];
    "missing or inconsistent raw step "+$r.id+" "+$label) |
  {key:($r.id+":"+$label), id:$r.id, site:$label, pair:$r.pair, wording:$trace.wording,
    job:$trace.job, home:$trace.home, offset:$index, required:$needed,
    prefix:($r.prompt + $pass.reply[:$index]), prompt_length:($r.prompt|length),
    earlier_assistant:[($r.first_prompt|length), (($r.first_prompt|length)+($r.first_reply|length))],
    user_ranges:$r.user_ranges, original_job:[$r.sources.job.start,$r.sources.job.period],
    original_home:[$r.sources.home.start,$r.sources.home.period],
    generated_periods:[$r.first_period,$r.home_period,$r.third_period,$r.fourth_period],
    action:$step.action, kind:$step.raw[0], proposal_kind:$step.proposal_raw[0],
    proposal_token:$step.proposal_raw[22], emitted:$step.raw[22], emitted_source:$step.source,
    incoming_cursor:$step.incoming_cursor, active_before:$step.active_before,
    release_pending:$step.release_pending};
($reference[0].rows|INDEX(.id)) as $ref |
($stream[0].rows|INDEX(.id)) as $actual |
[.[]|select(.action=="home") | . as $trace |
 $ref[.id] as $r | $actual[.id] as $raw | $raw.passes[-1] as $p |
 require(($trace.attempts==1 and $trace.retries==0) and $r.release_action=="home"
    and $r.reached and $trace.returned.emitted==$p.reply and $raw.reply==$p.reply
    and $r.prompt[:($r.first_prompt|length)]==$r.first_prompt
    and $r.prompt[($r.first_prompt|length):(($r.first_prompt|length)+($r.first_reply|length))]==$r.first_reply;
    "saved recorded prefix binding failed "+$r.id) |
 ($trace.returned.fourth.entry.offset) as $entry |
 ($trace.returned.wrong.offset) as $wrong |
 require($entry==$r.third_period+4 and $wrong>$entry
     and $r.expected_full[$wrong]==$trace.returned.wrong.need
     and $p.reply[$wrong]==$trace.returned.wrong.got;
     "first error or fourth-entry disagreement "+$r.id) |
 at($r;$trace;$p;"fourth_value_entry";$entry;$r.expected_full[$entry]),
 at($r;$trace;$p;"first_wrong";$wrong;$r.expected_full[$wrong])]
| require(length==64; "expected 32 requests and 64 sites")
