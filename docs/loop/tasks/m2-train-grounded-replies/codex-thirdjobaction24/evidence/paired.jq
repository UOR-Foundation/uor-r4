def require($ok;$why): if $ok then . else error($why) end;
def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def change($a;$b):
  if $a==null and $b==null then "both exact"
  elif $a!=null and $b==null then "became exact"
  elif $a==null and $b!=null then "lost exactness"
  else $b.offset-$a.offset end;
def compact($s): $s|if .==null then null else
  {at,action:[.boundary.word,.boundary.source],verified:.auth_release,literal,physical,terminal,wrong,source_miss,
   fourth_open:.fourth.open_words,home_entry:.fourth.entry_source,home_reads:.fourth.all_source,
   home_words:.fourth.all_words,after_home:.fourth.after_period.word} end;
($stop[0]|INDEX(.id)) as $ss | ($home[0]|INDEX(.id)) as $hh |
(map(.id)|sort) as $ids |
require($ids==($ss|keys) and $ids==($hh|keys);"different row IDs across arms") |
[.[]|. as $n | $ss[.id] as $s | $hh[.id] as $h |
 require((.action=="home" or .action=="stop") and .action==$s.action and .action==$h.action;"bad action joins") |
 {native:$n,correct:(if .action=="home" then $h else $s end),swapped:(if .action=="home" then $s else $h end)}] as $views |
if $which=="rows" then
  [$views[] | . as $v | .native | {id,pair,action,wording,job,home,job_span,home_span,
      native:{first:compact($v.native.first),returned:compact($v.native.returned),steps:$v.native.steps,retries:$v.native.retries},
      correct:{first:compact($v.correct.first),returned:compact($v.correct.returned),steps:$v.correct.steps,retries:$v.correct.retries},
      swapped:{first:compact($v.swapped.first),returned:compact($v.swapped.returned),steps:$v.swapped.steps,retries:$v.swapped.retries}}]
elif $which=="movement" then
  [$views|group_by(.native.action)[]|. as $g | ["first","returned"][] as $stage | ["correct","swapped"][] as $arm |
    {direction:$g[0].native.action,stage:$stage,arm:$arm,
     change:($g|hist(change(.native[$stage].wrong;.[$arm][$stage].wrong))),
     sites:($g|hist([.native[$stage].wrong.offset,.[$arm][$stage].wrong.offset])),
     first_tokens:($g|hist([.native[$stage].wrong.needed,.native[$stage].wrong.actual,.[$arm][$stage].wrong.needed,.[$arm][$stage].wrong.actual]))}]
else [$views[]|.[$which]] end
