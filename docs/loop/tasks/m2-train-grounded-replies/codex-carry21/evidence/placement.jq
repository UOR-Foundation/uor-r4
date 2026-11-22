def keys($q): $q.lookup.keys;
def inserts($base;$v):
 ($base|length) as $n|($v|length) as $m | ($m-$n) as $add |
 if $add<=0 then error("expected longer prompt") else
 [range(0;$n+1) as $i|select(($v[:$i]+$v[$i+$add:])==$base)|$i] as $possible |
 if ($possible|length)==0 then error("repeat instruction is not a simple insertion") else
   {added:$add,sites:$possible} end end;
def cmp($r;$x;$site):
 ($r.lookup!=null and $x.lookup!=null) as $eligible |
 {ids:[$r.id,$x.id],reached:[$r.reached_home,$x.reached_home],form_route_equal:($r.raw_forms==$x.raw_forms and $r.promoted_forms==$x.promoted_forms),
  real_home_periods:[$r.home_period,$x.home_period],source_ahead_is_repeat:(if $eligible then $x.home_period+1==$site else null end),
  release:(if $eligible then
   {positions:[$r.release_index,$x.release_index],prefix_equal:($r.reply[:$r.release_index]==$x.reply[:$x.release_index]),
    histories_equal:($r.lookup.history==$x.lookup.history),mask_equal:($r.lookup.mask==$x.lookup.mask),forms_equal:($r.lookup.forms==$x.lookup.forms),
    keys_equal:(keys($r)==keys($x)),keys_equal_without_tail:((keys($r)|map(del(.[4])))==(keys($x)|map(del(.[4])))),
    ahead:[$r.lookup.ahead,$x.lookup.ahead],baseline_next:[$r.reply[$r.release_index],$x.reply[$x.release_index]]}
   else null end)};
($manifest[0]|INDEX(.id)) as $m | ($plan[0]|INDEX(.pair_id)) as $planned |
group_by(.pair_id) | map(
 (INDEX(.[];$m[.id].intent)) as $t | $t.continue as $c | $t.near as $n | $t.away as $a |
 inserts($c.prompt;$n.prompt) as $ni|inserts($c.prompt;$a.prompt) as $ai|
 # Resolve a repeated BPE token at an insertion boundary using the original clause IDs.
 [$ni.sites[] as $i|$ai.sites[] as $j|select($n.prompt[$i:$i+$ni.added]==$planned[$c.pair_id].near.insertion.token_ids and $n.prompt[$i:$i+$ni.added]==$a.prompt[$j:$j+$ai.added])|
 {near:$i,away:$j,clause:$n.prompt[$i:$i+$ni.added]}] as $options |
 if ($options|length)!=1 then error("ambiguous or inconsistent paired clause sites") else $options[0] end as $loc |
 $planned[$c.pair_id] as $s |
 if $loc.near!=$s.near.insertion.prompt_token_range[0] or $loc.away!=$s.away.insertion.prompt_token_range[0]
    or $s.near.home_period_prompt_token+1!=$loc.near or $s.away.insertion.prompt_token_range[1]>$s.away.home_period_prompt_token
    or $n.prompt[$s.near.home_period_prompt_token+1]!=$loc.clause[0]
    or $a.prompt[$s.away.home_period_prompt_token+1]!=$c.prompt[$s.continue.home_period_prompt_token+1]
 then error("captured placement crosscheck failed") else . end |
 {triplet:$c.pair_id,wording:$c.wording,edit:$loc,
  near:cmp($c;$n;$loc.near),away:cmp($c;$a;$loc.away),near_vs_away:cmp($n;$a;$loc.away)})
