def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def stats:
 {rows:length,accepted:n(.admitted),correct_span:n(.correct_span),correct_admitted:n(.correct_admitted),
  retries:n(.retry),complete:n(.passes[-1].physical),first:n(.passes[0].physical),home_copy:n(.passes[-1].copied),
  home_only:(map(select(.stop=="home"))|{n:length,exact:n(.passes[-1].physical)}),
  stop_only:(map(select(.stop=="stop"))|{n:length,exact:n(.passes[-1].physical)}),
  visible_errors:(map(select(.passes[-1].wrong!=null))|hist(.passes[-1].wrong)),addresses:hist(.home)};
($conditions[0]|INDEX(.id)) as $cs |
map(. as $arm | [$arm[]|. + {placement:$cs[.id].home_placement,pair:$cs[.id].home_placement_pair,
 correct_span:(.locator!=null and .locator.candidate_count==1 and .locator.current_user==.user and
 .locator.candidate.value_start==.home and .locator.candidate.value_end==.home_end and .locator.candidate_token==.first_value_token),
 correct_admitted:(.locator!=null and .locator.admitted_start==.home and .locator.status=="accepted")} ] |
 {arm:.[0].arm,all:stats,by_placement:(group_by(.placement)|map({placement:.[0].placement,report:stats})),
  moves:(map(select(.pair!=null))|group_by(.pair)|map(
    if length!=2 then error("unpaired move") else . end |
    (first(.[]|select(.placement=="standard"))) as $s |(first(.[]|select(.placement!="standard"))) as $m |
    if $s.home==$m.home or $s.stop!=$m.stop or $s.job!=$m.job then error("bad source move") else
    {from:$s.home,to:$m.home,correct_both:($s.correct_admitted and $m.correct_admitted),s:$s.passes[-1].physical,m:$m.passes[-1].physical,
     placement:$m.placement} end) |
    {n:length,correct_both:n(.correct_both),same_reply_score:n(.s==.m),loss:n(.s==true and .m==false),gain:n(.s==false and .m==true),
     address_moves:hist([.from,.to]),by_type:hist([.placement,.s,.m])}),
  foil:(map(select(.locator.status=="wrong_address"))|{n:length,distinct_equal_job:n(.locator.proposed_start==.job and .job!=.home
     and .locator.proposed_token==.first_value_token and .locator.same_token==true),zero_attempts:n(.passes==[])}),
  statuses:hist(.locator.status)})
