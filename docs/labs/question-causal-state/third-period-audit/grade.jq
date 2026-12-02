include "common";

def raw_arms: ["native","stored-nothing","stored-home","populated-nothing","populated-home"];
def scores: raw_arms+["stored-correct","stored-swap","populated-correct","populated-swap"];
def resolved($arm;$intent):
  ($arm|split("-")) as $parts |
  if ($parts[-1]|IN("correct","swap")) then
    ($parts[0]+"-"+ (if ($intent=="continue")==($parts[1]=="correct") then "home" else "nothing" end))
  else $arm end;
def primitive($step):
  if $step==null then null else $step|{index,kind,form,source,emitted,action,entry,raw} end;
def value_read($p;$g;$context;$n):
  ($p.steps[$n+3]) as $step |
  {index:($n+3), expected:$g.home[3], actual:$p.reply[$n+3], read:primitive($step),
   home_entry_start:$context.home_entry_start,
   origin:(if $step==null then "missing"
     elif $step.source==null then "no-address"
     elif $step.source==$context.home_entry_start then "original-home-entry"
     elif $step.source>= $context.prompt_length then "generated-reply"
     else "other-prompt-address" end)};
def score($p;$g;$context):
  if $p==null then null else
    ($g.prefix|length) as $n | first_difference($p.reply;$g.gold) as $i |
    ($p.reply[:$n]==$g.prefix) as $three |
    ($three and $p.reply[$n]==$g.home[0]) as $opener |
    (if $opener and $g.intent=="continue" then
      first_difference($p.reply[$n+1:];$g.gold[$n+1:]) as $i |
      if $i!=null then $n+1+$i else null end
    else null end) as $fourth_wrong |
    {exact:($i==null), terminal:$p.terminal, three_exact:$three, discarded:$p.discarded,
     reached_restore:($p.third_period!=null), restore_on_expected_boundary:($p.third_period.index==$n and $three),
     first_wrong:(if $i==null then null else {index:$i,expected:$g.gold[$i],actual:$p.reply[$i],read:primitive($p.steps[$i])} end),
     fourth_opener:$opener, fourth_opener_read:(if $three then primitive($p.steps[$n]) else null end),
     fourth_text_exact:($three and $p.reply[$n:$n+($g.home|length)]==$g.home),
     fourth_value_read:(if $opener and $g.intent=="continue" then value_read($p;$g;$context;$n) else null end),
     first_after_fourth_opener:(if $opener and $g.intent=="continue" then
       {index:($n+1),expected:$g.gold[$n+1],actual:$p.reply[$n+1],read:primitive($p.steps[$n+1])} else null end),
     first_wrong_after_fourth_opener:(if $fourth_wrong==null then null else
       {index:$fourth_wrong,expected:$g.gold[$fourth_wrong],actual:$p.reply[$fourth_wrong],
        read:primitive($p.steps[$fourth_wrong])} end),
     restore:$p.third_period, reply:$p.reply}
  end;
def counts($rows;$a;$pass):
  [$rows[].grades[$a][$pass] | select(.!=null)] as $p |
  {attempted:($rows|length),reached:($p|length),discarded:([$p[]|select(.discarded)]|length),
   third_exact:([$p[]|select(.three_exact)]|length), exact:([$p[]|select(.exact)]|length),
   reached_restore:([$p[]|select(.reached_restore)]|length),
   restore_on_expected_boundary:([$p[]|select(.restore_on_expected_boundary)]|length),
   original_home_form_absent:([$p[]|select(.restore!=null and (.restore.home_form_present|not))]|length),
   queried:([$p[]|select(.restore.queried!=null)|.restore.queried|[.outcome,.present,.populated,.eligible]]
     |group_by(.)|map({outcome:.[0][0],rows_present:.[0][1],rows_populated:.[0][2],eligible:.[0][3],count:length})),
   fourth_opener:([$p[]|select(.fourth_opener)]|length),
   fourth_text_exact:([$p[]|select(.fourth_text_exact)]|length),
   fourth_value_read:([$p[].fourth_value_read|select(.!=null)|[.expected,.actual,.origin,.read.kind]]
     |group_by(.)|map({read:.[0],count:length})),
   first_wrong:([$p[].first_wrong|select(.!=null)|[.index,.expected,.actual]]
     |group_by(.)|map({error:.[0],count:length})),
   first_after_fourth_opener:([$p[].first_after_fourth_opener|select(.!=null)|[.expected,.actual,.read.kind,.read.form,.read.source]]
     |group_by(.)|map({read:.[0],count:length})),
   first_wrong_after_fourth_opener:([$p[].first_wrong_after_fourth_opener|select(.!=null)|[.index,.expected,.actual,.read.kind,.read.form,.read.source]]
     |group_by(.)|map({error:.[0],count:length}))};
def exact_pairs($rows;$a;$pass):
  [$rows|group_by(.pair)[] | select(all(.[];.grades[$a][$pass].exact==true))]|length;
def grade($rows):
  reduce scores[] as $a ({}; .[$a]=(reduce ("first","retained") as $pass ({}; .[$pass]={
    stop:counts([$rows[]|select(.intent=="stop")];$a;$pass),
    continue:counts([$rows[]|select(.intent=="continue")];$a;$pass),
    exact_pairs:exact_pairs($rows;$a;$pass)})));

only_document("reference";$gold) as $g | only_document("trajectory";$trace).rows as $a |
($g|map(.id)|sort) as $ids |
require(($ids|length)==128 and ($ids|unique)==$ids and
  ($a|map(.id)|unique|length)==($a|length) and (($a|map(.id))-$ids|length)==0 and
  all($g|group_by(.pair)[]; (map(.intent)|sort)==["continue","stop"]);
  "reference, trajectory or matched pair IDs differ") |
INDEX($a[];.id) as $by |
[$g[] as $r | $by[$r.id] as $t |
  {id:$r.id,pair:$r.pair,wording:$r.wording,intent:$r.intent,gold:$r.gold,
   grades:(reduce scores[] as $policy ({}; resolved($policy;$r.intent) as $arm |
     .[$policy]={raw_arm:$arm,first:score($t.arms[$arm][0];$r;$t),retained:score($t.arms[$arm][-1];$r;$t)}))}] as $rows |
{attempted:($g|length),reached:($a|length),summary:grade($rows),rows:$rows}
