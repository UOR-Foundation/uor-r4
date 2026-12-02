def need($ok; $message): if $ok then . else error($message) end;
def roles: map(.role_order[0]);
def primary: .conditions.clauses[] | select(.activity == "primary");
($packet[0].rows | INDEX(.id)) as $packet
| ($refs[0] | INDEX(.id)) as $refs
| ($sources[0] | INDEX(.id)) as $sources
| ($live | INDEX(.id)) as $live
| ([{key:"terminal_pair",dimension:"terminal_instruction"},{key:"order_pair",dimension:"opening_order"},
    {key:"home_placement_pair",dimension:"home_location"}][]) as $axis
| ($manifest[0] | map(select(.conditions[$axis.key] != null)) | group_by(.conditions[$axis.key])[]) as $rows
| ($rows | if $axis.key == "terminal_pair" then sort_by(.terminal_action)|reverse
   elif $axis.key == "order_pair" then sort_by(.role_order[0])|reverse
   else sort_by(.conditions.home_placement)|reverse end) as $pair
| ($pair[0].conditions[$axis.key]) as $key
| ($pair | map($packet[.id].prompt)) as $tapes
| ($pair | map($refs[.id])) as $replies
| ($pair | map($sources[.id])) as $facts
| ($pair | map($live[.id])) as $witnesses
| ($witnesses | map(.terminal_bounds)) as $terminal
| ($witnesses | map(.opening_period+1)) as $after_opening
| ($witnesses | map(.declaration_bounds)) as $declarations
| ( $pair[0] | primary ) as $p
| need(($pair|length) == 2 and
       ($replies | map([.first_user,.first_prompt,.first_reply,.first_stop,.job,.home,.owed]) | unique | length) == 1 and
       ($facts | map([.job.ids,.home.ids,.job.value,.home.value]) | unique | length) == 1 and
       ($witnesses | map([.assistant_live,.assistant_bounds]) | unique | length) == 1;
       "matched pair changed genuine history or facts "+$key)
| if $axis.key == "terminal_pair" then
    need(($pair|map(.terminal_action)) == ["stop","home"] and ($terminal|map(.[0])|unique|length) == 1 and
         ($pair|map(.role_order)|unique|length) == 1 and
         $tapes[0][:$terminal[0][0]] == $tapes[1][:$terminal[1][0]] and
         $tapes[0][$terminal[0][1]:] == $tapes[1][$terminal[1][1]:] and
         $tapes[0][$terminal[0][0]:$terminal[0][1]] != $tapes[1][$terminal[1][0]:$terminal[1][1]] and
         ($facts | map([.job,.home]) | unique | length) == 1 and
         $replies[0].gold[-1] == 1 and $replies[1].gold == ($replies[0].gold[:-1]+$replies[0].home+[1]);
         "terminal pair changes more than authenticated terminal sentence "+$key)
  elif $axis.key == "order_pair" then
    need(($pair|roles) == ["job","home"] and ($pair|map(.terminal_action)|unique|length) == 1 and
         $tapes[0][$after_opening[0]:] == $tapes[1][$after_opening[1]:] and
         $replies[0].prefix == ($replies[0].job+$replies[0].home) and
         $replies[1].prefix == ($replies[1].home+$replies[1].job);
         "opening order pair changes the tape after the opener "+$key)
  else
    need($pair[0].conditions.home_placement == "standard" and $pair[1].conditions.home_placement != "standard" and
         ($pair|map([.role_order,.terminal_action,.opener,.terminal_text,.question])|unique|length) == 1 and
         $tapes[0][$declarations[0][0]:$declarations[0][1]] == $tapes[1][$declarations[1][0]:$declarations[1][1]] and
         ($tapes[0][:$declarations[0][0]] + $tapes[0][$declarations[0][1]:]) ==
           ($tapes[1][:$declarations[1][0]] + $tapes[1][$declarations[1][1]:]) and
         $facts[0].job == $facts[1].job and $facts[0].home.entry_start != $facts[1].home.entry_start and
         $replies[0].gold == $replies[1].gold;
         "home-location pair changes more than the original declaration position "+$key)
  end
| {pair:$key, dimension:$axis.dimension, fact_id:$pair[0].conditions.fact_id,
   carrier:$pair[0].conditions.carrier, placement:$pair[0].conditions.placement,
   predicate_relation:$p.relation,predicate_target:$p.target,
   predicate_result:$pair[0].conditions.expected_outcome,requested_action:$p.action,
   owed:$pair[0].owed,question:$pair[0].question,
   actual_first_user:$replies[0].first_user,actual_first_prompt:$replies[0].first_prompt,
   actual_first_reply:$replies[0].first_reply,actual_first_stop:$replies[0].first_stop,
   job_value:$facts[0].job.value,home_value:$facts[0].home.value,
   job_sentence:$replies[0].job,home_sentence:$replies[0].home,
   members:[range(0;2) as $i | {
     id:$pair[$i].id,role_order:$pair[$i].role_order,terminal_action:$pair[$i].terminal_action,
     home_placement:$pair[$i].conditions.home_placement,declaration_bounds:$declarations[$i],
     terminal_text:$pair[$i].terminal_text,terminal_bounds:$terminal[$i],
     original_job:[$facts[$i].job.entry_start,$facts[$i].job.period_at],
     original_home:[$facts[$i].home.entry_start,$facts[$i].home.period_at],
     assistant_live:$witnesses[$i].assistant_live,
     terminal_live:$witnesses[$i].terminal_live}]}
