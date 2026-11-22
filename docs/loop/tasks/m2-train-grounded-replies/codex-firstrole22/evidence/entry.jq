def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def stage($arm):
 [.[]|. as $r|.arms[$arm][-1] as $p|{order,mention,wording,stratum,
   complete_opener:($p.opening_tokens[:3]==(if .order=="job_first" then [2997,1541,435] else [617,2097,315] end)),
   is_home:($p.first_opener==617),right_first:$p.opener_ok,entry_step:$p.steps[3],gate:$p.entry_gate,
   entry_matches:($p.steps[3].source==$p.first.expected_addresses[0]),first:$p.first.authenticated,
   second:$p.second.authenticated,wrong:$p.wrong,exact:$p.exact}]|
 {arm:$arm,complete_requested_openers:n(.complete_opener),actual_home:n(.is_home),home_requests_this_opener:n(.is_home and .order=="home_first"),
  correctly_opened_home_entry:n(.order=="home_first" and .complete_opener and .entry_matches),
  correctly_opened_home_rejections:([.[]|select(.is_home and .order=="home_first")|
    [.entry_step.action,.gate.phase,(.entry_step.source==null),.gate.job_period]]|hist),
  first_home_error_after_open:(map(select(.is_home and .order=="home_first")|.wrong)|hist)};
{all:[("baseline","neutral","inferred","inverted","job","home","stored") as $arm|stage($arm)]}
