def tally: length;
def count_if(f): map(select(f))|length;
def distribution(f): group_by(f)|map({key:(.[0]|f),count:length});
def both($what):
  map(select(.[$what]!=null))|group_by(.[$what])|map(select(length==2))|
  {pairs:length, both_exact:count_if(all(.[];.exact)),both_first_openers:count_if(all(.[];.returned_first==.expected_first))};
def totals:
  {issued:length, exact:count_if(.exact),first_exact:count_if(.first_exact),
   stop_exact:count_if(.completion=="stop" and .exact),fourth_exact:count_if((.spans|length)==4 and .exact),
   fourth_issued:count_if((.spans|length)==4),fourth_source:count_if((.spans|length)==4 and .spans[3].cursor_complete),
   fourth_exact_and_source:count_if(.exact and (.spans|length)==4 and .spans[3].cursor_complete),
   all_copies:count_if((.spans|length)>0 and all(.spans[];.cursor_complete)),
   first_opener_correct:count_if(.returned_first==.expected_first),
   final_choice_at_target_offset:count_if(.boundary!=null and .boundary.expected==.boundary.emitted),
   first_steps:(map(.first_steps)|add),executed_steps:(map(.executed_steps)|add),
   returned_steps:(map(.returned_steps)|add), retries:(map(.retries)|add),
   learned_applied:count_if(.used_learned),ended_eos:count_if(.stop=="eos"),
   missing_second:count_if(.turns<2), first_prompt_tokens:(map(.first_prompt_ids)|add),
   first_turn_returned_tokens:(map(.first_reply_ids)|add), second_prompt_tokens:(map(.second_prompt_ids)|add),
   stop_continue:both("pair"),role_order:both("role_pair")};
{totals:totals,by_wording:(group_by(.wording)|map({wording:.[0].wording}+totals)),
 by_fact_order:(group_by(.order)|map({order:.[0].order}+totals)),
 by_requested_order:(group_by(.requested)|map({order:.[0].requested}+totals)),
 first_wrong:distribution(.first_wrong),returned_wrong:distribution(.returned_wrong)}
