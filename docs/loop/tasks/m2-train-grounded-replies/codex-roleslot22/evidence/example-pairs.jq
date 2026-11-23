def summaries($rows;$idx):
 [$rows[] as $r|$idx[$r.id] as $case|{id:$r.id,mention:$r.mention_first,opening_request:$case.opening,
   gold:$r.gold,expected_roles:$case.roles,arms:($r.arms|with_entries(
      select(.key=="current" or .key=="bound" or .key=="correct" or .key=="swapped")|
      .value|= (last|{first:.opening.emitted,form:.opening_winner.form,exact,wrong,reply,gate:.terminal_detail.gate})))}];
($packet[0].cases|INDEX(.id)) as $idx|group_by([.wording,.order])|map(group_by(.mention_pair)|sort_by(
  map(select((.arms.current[-1].opener_ok|not) and .arms.bound[-1].opener_ok))|length
 )|last|sort_by(.mention_first)|{wording:first.wording,order:first.order,rows:summaries(.;$idx)})
