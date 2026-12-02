def n(f): map(select(f))|length;
def dist: group_by(.)|map({value:.[0],n:length});
def bits($p): [.[]|.[$p]] as $all |
  [$all[].entry_events[]] as $entry | [$all[].opening_events[]] as $open |
  {exact:($all|n(.token_exact)),steps:([$all[].steps]|add//0),
   offsets:([$all[].wrong.offset]|dist),
   wrong_tokens:([$all[]|select(.wrong!=null)|[.wrong.expected_piece,.wrong.actual_piece]]|dist),
   home_opportunities:($all|n(.home_start!=null)),
   home_prefix:($all|n(.prefix_to_home)),exact_home_entry:($all|n(.prefix_to_home and .home_actual==.home_start)),
   home_copy_through_period:($all|n(.prefix_to_home and .home_through_period)),
   admitted:($entry|n(.decision=="admitted")),refusals:([$entry[]|select(.decision=="refused")|.reason]|dist),
   deliberate_equal_id_rivals:($entry|n(.candidate.token!=null and .candidate.token==.proposed.token and
      .rival!=null and .proposed.source==.rival.source and .proposed.source!=.expected)),
   retained_steps:($open|n(.action=="replayed")),native_retained_steps:($open|n(.action=="native")),
   refused_opening_steps:([$open[]|select(.action=="refused")|.reason]|dist)};
def pairs($p): map(select(.completion=="stop" or .completion=="continue"))|group_by(.pair)|
  n(length==2 and (map(.completion)|sort)==["continue","stop"] and (map(.expected_text)|unique|length)==2 and
    all(.[];.[$p].token_exact));
def breakdown($b):
  {arm:.[0].arm,issued:length,exact:n(.exact),retries:n(.retried),retry_steps:([.[]|select(.retried)|.returned.steps]|add//0),
   first:bits("first"),returned:bits("returned"),exact_pairs_first:pairs("first"),exact_pairs_returned:pairs("returned"),
   returned_movement:([.[] | . as $c|$b[.id] as $prior |
     if .exact and $prior.exact then "kept_exact" elif .exact then "became_exact" elif $prior.exact then "lost_exact"
     elif .returned.wrong.offset>$prior.returned.wrong.offset then "later"
     elif .returned.wrong.offset<$prior.returned.wrong.offset then "earlier" else "same_offset" end]|dist),
   stops_preserved:n(.completion=="stop" and $b[.id].exact and .exact),
   exact_stops_lost:n(.completion=="stop" and $b[.id].exact and (.exact|not))};
($old|INDEX(.id)) as $b |
{arms:(group_by(.arm)|map(breakdown($b))),
 horizons:(group_by([.horizon,.arm])|map({horizon:.[0].horizon}+breakdown($b))),
 by_completion:(group_by([.horizon,.completion,.arm])|map({horizon:.[0].horizon,completion:.[0].completion}+breakdown($b)))}
