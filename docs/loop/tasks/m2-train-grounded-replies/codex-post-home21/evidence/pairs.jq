def listdiff($a;$b): [range(0;([$a,$b]|map(length)|max)) as $i |select($a[$i]!=$b[$i])|$i];
def range_in($s;$x;$y): $s!=null and $s>=$x and $s<$y;
def changes($a;$b):
 ($a|length) as $n | ($b|length) as $m | ([$m,$n]|min) as $short |
 (first(range(0;$short) as $i | select($a[$i]!=$b[$i])|$i)//$short) as $i |
 (first(range(0;$short-$i) as $j | select($a[$n-1-$j]!=$b[$m-1-$j])|$j)//($short-$i)) as $j |
 {prefix:$i,suffix:$j,two:[$i,$n-$j],three:[$i,$m-$j],two_ids:$a[$i:$n-$j],three_ids:$b[$i:$m-$j]};
($diff[0]|INDEX(.pair_id)) as $bound | group_by(.pair_id)|map(
 (map(select(.intent=="continue"))[0]) as $a | (map(select(.intent=="extend"))[0]) as $b |
 changes($a.prompt;$b.prompt) as $e |
 $bound[$a.pair_id] as $seal |
 if $e.two!=$seal.continue.prompt_token_range or $e.three!=$seal.extend.prompt_token_range or $e.three_ids!=$seal.extend.token_ids
 then error("actual edit disagrees with sealed byte/token alignment") else . end |
 {pair_id:$a.pair_id,wording:$a.wording,ids:[$a.id,$b.id],edit:$e,
 entered:[$a.reached_home,$b.reached_home],raw_forms:[$a.raw_forms,$b.raw_forms],
 promoted_forms:[$a.promoted_forms,$b.promoted_forms],job_lookup:[$a.job_period_lookup,$b.job_period_lookup],
 home_starts:[$a.home_source,$b.home_source],home_periods:[$a.home_period,$b.home_period],
 stop_query:$a.lookup,third_query:$b.lookup,
 prefix_first_different_reply:(listdiff($a.reply;$b.reply)|.[0]),
 paired_release:(if $a.reached_home and $b.reached_home then {
   emitted_prefix_equal:($a.reply[:$a.release_index]==$b.reply[:$b.release_index]),
   reply_histories_equal:([$a.steps[].history]==[$b.steps[].history]),
   original_forms_equal:($a.promoted_forms==$b.promoted_forms),forms_equal:($a.lookup.forms==$b.lookup.forms),
   history_equal:($a.lookup.history==$b.lookup.history),mask_equal:($a.lookup.mask==$b.lookup.mask),
   ahead:[$a.lookup.ahead,$b.lookup.ahead],ahead_equal:($a.lookup.ahead==$b.lookup.ahead),
   ahead_inside_changed_span:[range_in($a.home_period+1;$e.two[0];$e.two[1]),range_in($b.home_period+1;$e.three[0];$e.three[1])],
   third_edit_source_reads:[$b.steps[]|select(.i<$b.release_index and range_in(.src;$e.three[0];$e.three[1]))|[.i,.src,.token]],
   keys_equal_without_tail:(($a.lookup.keys|map(del(.[4])))==($b.lookup.keys|map(del(.[4])))),
   retry_and_miss_flags_equal:([$a.lookup.empty_read,$a.lookup.missed_before]==[$b.lookup.empty_read,$b.lookup.missed_before]),
   keys_equal:($a.lookup.keys==$b.lookup.keys),key_positions_different:listdiff($a.lookup.keys;$b.lookup.keys),
   stop_action:$a.reply[$a.release_index],third_action:$b.reply[$b.release_index]} else null end)})
