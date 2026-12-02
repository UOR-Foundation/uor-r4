def hist:group_by(.)|map({value:.[0],n:length});
def twin($row;$a):$row.arms[$a][-1]|{opener:.opening_role,opener_ok,first_two,exact,wrong,reply};
def pair($a):
 group_by(.mention_pair)|map(sort_by(.mention_first)|.[0] as $h|.[1] as $j|
 if [$h.mention_first,$j.mention_first]!=["home","job"] or ($h.order!=$j.order or $h.owed!=$j.owed or $h.terminal_action!=$j.terminal_action or $h.ending!=$j.ending or $h.gold!=$j.gold)
 then error("mention twins mismatch") else . end|
 twin($h;$a) as $x|twin($j;$a) as $y|
 {pair:$h.mention_pair,order:$h.order,wording:$h.wording,owed:$h.owed,terminal_action:$h.terminal_action,
  id_home_mention:$h.id,id_job_mention:$j.id,exact:[$x.exact,$y.exact],starts:[$x.opener,$y.opener],
  both_openers:($x.opener_ok and $y.opener_ok),stable_start:($x.opener==$y.opener),stable_reply:($x.reply==$y.reply),first_errors:[$x.wrong,$y.wrong]});
. as $rows|{by_arm:[("current","bound","correct","swapped") as $a|pair($a)|
 {arm:$a,cells:[group_by([.order,.wording])[]|{order:first.order,wording:first.wording,n:length,
         start_pairs:map(.starts)|hist,exact_pairs:map(.exact)|hist,first_error_pairs:map(.first_errors)|hist}]}],
 changes:(($rows|pair("current")) as $old|($rows|pair("bound")) as $new|
 [range(0;($old|length)) as $i|$old[$i] as $x|$new[$i] as $y|{order:$x.order,wording:$x.wording,
  was:$x.exact,now:$y.exact,old_start:$x.starts,new_start:$y.starts,stable_was:$x.stable_reply,stable_now:$y.stable_reply}]|
 {exact:map([.was,.now])|hist,reply_stability:map([.stable_was,.stable_now])|hist,openers:map([.order,.old_start,.new_start])|hist}),
 examples:($rows|pair("bound")|group_by([.order,.wording,.exact,.starts])|map(.[0]))}
