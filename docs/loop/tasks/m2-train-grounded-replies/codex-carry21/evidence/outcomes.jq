def freq(f): map(f)|group_by(.)|map({v:.[0],n:length});
def n(f): map(select(f))|length;
def metrics($p):
 [.[] as $r|$r.arms[$p] as $s|$r.arms["job-neutral"] as $j|$r.arms.baseline as $b|
  {id:$r.id,intent:$r.intent,wording:$r.wording,pair:$r.pair_id,full_text:$s.through_text,exact:$s.exact,
   reached:$r.reached,home:$s.through_home,entry:($s.entry!=null),all_home_sources:$s.full_addressed_span,
   terminal:$s.terminal,first:$s.first,actual:$s.actual_piece,expected:$s.expected_piece,
   phase:(if $s.exact then "exact" elif $s.first<$r.job_boundary then "before job period"
     elif $s.first==$r.job_boundary then "after job" elif $s.first<$r.home_boundary then "inside home"
     elif $s.first==$r.home_boundary then "after home" else "after third opener" end),
   third_prefix:(if $r.intent!="continue" and $s.through_home then ($s.first//($r.gold|length))-$r.home_boundary else null end),
   first_from_home:(if $s.first!=null then $s.first-$r.home_boundary else null end),
   vs_job:(if $s.first==$j.first then "same" elif $s.exact or ($j.first!=null and $s.first>$j.first) then "later" else "earlier" end),
   changed_vs_job:($s.reply!=$j.reply),changed_vs_baseline:($s.reply!=$b.reply)}];
def summarize:{attempts:length,reached:n(.reached),entry:n(.entry),all_home_sources:n(.all_home_sources),through_home:n(.home),through_text:n(.full_text),exact:n(.exact),
  first_stage:freq(.phase),third_prefix_if_home:(map(select(.third_prefix!=null))|freq(.third_prefix)),
  first_wrong:(map(select(.first!=null))|freq([.phase,.expected,.actual,.first])),relative_if_entered:(map(select(.entry and .first!=null))|freq([.first_from_home,.expected,.actual])),
  movement_vs_job:freq(.vs_job),changed_vs_job:n(.changed_vs_job),changed_vs_baseline:n(.changed_vs_baseline),terminals:freq(.terminal)};
.rows as $r | {total:($r|length),triplets:.triplets,arms:(reduce ($r[0].arms|keys[]) as $p ({};($r|metrics($p)) as $g |
 .[$p]={intents:($g|group_by(.intent)|map({key:.[0].intent,value:summarize})|from_entries),
  matched:($g|group_by(.pair)|{stop_near:n(all(.[]|select(.intent!="away");.exact)),stop_away:n(all(.[]|select(.intent!="near");.exact)),triplet:n(all(.[];.exact))}),
  by_wording:($g|group_by([.intent,.wording])|map({intent:.[0].intent,wording:.[0].wording,value:summarize}))}))}
