($conditional | INDEX(.id)) as $old |
($revised | INDEX(.id)) as $new |
([$reference[0][] as $ref | $ref.units[1] | select(.role=="home") | .+{pair:$ref.pair}] | INDEX(.pair)) as $homes |
[$reference[0][] as $ref |
 $homes[$ref.pair] as $home |
 $new[$ref.id].record.turns as $turns | $turns[1].question_reader_trace as $trace |
 $old[$ref.id].record.turns[1].question_reader_trace as $before |
 ($turns[0].prompt_ids + $turns[0].reply_ids | length) as $base |
 $trace.home_handoff.checkpoint as $checkpoint |
 select($checkpoint != null) |
 ($checkpoint.prefix|length) as $opening_start |
 ($opening_start + ($checkpoint.opening|length)) as $at |
 $trace.first[$at].ladder.copy as $later |
 ($checkpoint.declaration_binding) as $binding |
 ($turns[1].prompt_ids) as $tape |
 ($binding.expected_value_source) as $source |
 ($tape[$source]) as $token |
 ($checkpoint.prefix == $ref.expected[:$home.output_start]
  and $checkpoint.source == $base+$ref.units[0].source_start
  and [$checkpoint.opening[].read.token] == $home.opener) as $targeted |
 if $checkpoint.value_entry != null or $source < $base or $source > $binding.period
    or $binding.period >= ($tape|length) or $tape[$binding.period] != 16
    or $binding.ordered_pair != [$checkpoint.opening[-2:][]|.read.token]
    or $binding.ordered_pair != $tape[($source-2):$source]
    or ($targeted and ($source != $base + $home.source_start or $binding.period != $base + $home.source_period))
 then error("revised checkpoint binding disagrees with current-user tape: " + $ref.id) else . end |
 {id:$ref.id,horizon:$ref.horizon,completion:$ref.completion,order:$ref.order,wording:$ref.wording,
  targeted:$targeted, expected_source:$source,expected_id:$token,
  first_later_proposal:$later,
  disposition:(if $later==null then "absent" elif $later.source==$source
    and $later.token==$token then "correct" else "wrong" end),
  played_opening:[($trace.retry // [])[$opening_start:$at][] | .retained_opening.action],
  preceding_conditional_checkpoint:($before.home_handoff.checkpoint as $conditional_checkpoint |
    $conditional_checkpoint != null and $conditional_checkpoint.prefix == $checkpoint.prefix
    and $conditional_checkpoint.opening == $checkpoint.opening),
  same_first_reply:([$trace.first[].words[22]]==[($before.first // [])[].words[22]])}]
| {cases:.,by_later_proposal:(group_by([.targeted,.disposition]) | map({targeted:.[0].targeted,disposition:.[0].disposition,count:length,
    missed_by_conditional:([.[]|select(.preceding_conditional_checkpoint|not)]|length)}))}
