def require($ok;$why): if $ok then . else error($why) end;
($gold[0]|[.[]|.openings[]|.cases[]]|INDEX(.id)) as $labels |
require(($rows|length)==4 and ($rows|map(.case_id)|sort)==($labels|keys); "protected row identity") |
[$rows[] as $r | $labels[$r.case_id] as $g |
 require($r.user_range==$g.user and $g.prompt_ids[$g.user[0]:$g.user[1]]==($r.candidates|map(.address.token_id)); "opening changed") |
 $g.target.source_ids as $span | $g.target.span.start as $start |
 require($g.target.kind=="source" and ($span|length)==1 and $g.target.span.end==$start+1 and $g.prompt_ids[$start]==$span[0]; "original site mismatch") |
 [$r.candidates[].address|select(.token_id==$span[0])|.position] as $sites |
 require(($sites|index($start))!=null and ($sites|length)>=2; "true same-ID rival missing") |
 {case_id:$r.case_id,first_token:$span[0],authentic_start:$start,eligible_same_id_sites:$sites,
  latest_right:($sites[-1]==$start), earliest_right:($sites[0]==$start)}] |
{rows:.,earliest_correct:(map(select(.earliest_right))|length),latest_correct:(map(select(.latest_right))|length)}
