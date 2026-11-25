def n(f):map(select(f))|length;
def events($p):
  [.[]|.[$p]] as $all | [$all[].first_home|select(.!=null and .opening)] as $home |
  {exact:($all|n(.exact)),steps:([$all[].steps]|add//0),eos:($all|n(.stop=="eos")),
   intact_home_openings:($home|length),
   named_home_entry:($home|n(.named_entry=="exact")),physical_home_entry:($home|n(.physical_exact_entry)),
   physical_to_home_period:($home|n(.physical_through_period)),
   verified_entry:($home|n(.decision=="admitted")),
   active_through_home_period:($home|n(.physical_through_period and .cursor_at_period=="released")),
   swapped_same_id_refused:($home|n(.decision=="refused" and .refusal=="address_mismatch"
     and .proposed.source==.rival_address and .proposed.token==.expected_id)),
   correct_fallback_after_refusal:($home|n(.decision=="refused" and .refusal=="address_mismatch" and .physical_exact_entry)),
   wrong_same_token_actually_emitted_from_rival:($home|n(.equal_id_wrong_source and .selected==.rival_address)),
   offsets:([$all[].first_wrong.offset]|group_by(.)|map({at:.[0],n:length})),
   intent_followed:($all|n(.decision.followed_intent)),intact_before_decision:($all|n(.decision.previous_prefix_exact))};
def pairs($p): group_by(.pair)|n(length==2 and (map(.completion)|sort)==["continue","stop"]
  and all(.[];.[$p].exact) and (map(.expected_text)|unique|length)==2);
def summary: {arm:.[0].arm,issued:length,required_first_home:n(.returned.first_home!=null),retried:n(.retry),
  retried_steps:([.[]|select(.retry)|.returned.steps]|add//0),
  paired_first:pairs("first"),paired_returned:pairs("returned"),first:events("first"),returned:events("returned")};
{overall:(group_by(.arm)|map(summary)),
 by_horizon:(group_by([.horizon,.arm])|map({horizon:.[0].horizon}+summary)),
 by_order:(group_by([.order,.arm])|map({order:.[0].order}+summary)),
 by_completion:(group_by([.horizon,.completion,.arm])|map({horizon:.[0].horizon,completion:.[0].completion}+summary))}
