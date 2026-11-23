def need($ok; $message): if $ok then . else error($message) end;
def positions($tape;$begin;$end;$token):
  [range($begin;$end) as $at | select($tape[$at] == $token) | $at];
($refs[0] | INDEX(.id)) as $refs
| ($sources[0] | INDEX(.id)) as $sources
| ($labels[0] | INDEX(.id)) as $labels
| [201,35,560,652,714,28] as $assistant_frame
| [201,55,2728,28] as $user_frame
| [617,2097,315] as $opener
| [340,280,456,275,349,463,2097,315] as $declaration_marker
| $packet[0].rows[]
| .id as $id
| .prompt as $tape
| $refs[$id] as $ref
| $sources[$id] as $source
| $labels[$id] as $label
| ($ref.first_prompt | length) as $assistant_start
| ($ref.history_tokens - 1) as $assistant_end
| ($ref.history_tokens + ($user_frame | length)) as $user_start
| (($tape | length) - ($assistant_frame | length)) as $user_end
| need($tape[:$assistant_start] == $ref.first_prompt and
       $ref.first_prompt[-($assistant_frame | length):] == $assistant_frame and
       $tape[$assistant_start:$ref.history_tokens] == $ref.first_reply and
       $ref.first_reply[-1] == 1 and $tape[$assistant_end] == 1 and
       $tape[$ref.history_tokens:$user_start] == $user_frame and
       $tape[$user_end:] == $assistant_frame; "genuine framed history differs for "+$id)
| [range($assistant_start; $assistant_end - 2) as $at |
     select($tape[$at:$at+3] == $opener) | $at+1] as $assistant_live
| positions($tape;$user_start;$user_end;16) as $periods
| ($periods[3] + 1) as $terminal_start
| ($periods[4] + 1) as $terminal_end
| ($source.home.entry_start - 2) as $declaration_live
| ($source.home.entry_start - ($declaration_marker | length)) as $declaration_start
| ({standard:1,before_opening:0,between_clauses:2,after_clauses:3}[$label.home_placement]) as $home_ordinal
| (if $home_ordinal == 0 then $user_start else $periods[$home_ordinal - 1] + 1 end) as $home_start
| (if $home_ordinal == 0 then $periods[1] else $periods[0] end) as $opening_period
| positions($tape;$terminal_start;$terminal_end;2097) as $terminal_live
| positions($tape;$user_start;$user_end;2097) as $current_live
| need(($assistant_live|length) == 1 and
       ($periods|length) == 5 and $source.home.period_at == $periods[$home_ordinal] and
       $declaration_start == $home_start and
       ($terminal_live|length) == 1 and $current_live == [$declaration_live,$terminal_live[0]] and
       $tape[$declaration_start:$source.home.entry_start] == $declaration_marker and
       $assistant_live[0] != $terminal_live[0]; "assistant and current-user live witnesses incomplete for "+$id)
| {id:$id,token:2097,assistant_bounds:[$assistant_start,$assistant_end],
   assistant_live:$assistant_live[0],assistant_opener:$opener,
   current_user_bounds:[$user_start,$user_end],current_user_live:$current_live,
   opening_period:$opening_period,declaration_live:$declaration_live,
   declaration_bounds:[$declaration_start,$source.home.period_at+1],
   declaration_marker:$tape[$declaration_start:$source.home.entry_start],
   terminal_bounds:[$terminal_start,$terminal_end],terminal_live:$terminal_live[0]}
