($g[0].rows|INDEX(.id)) as $graded | ($before[0].rows|INDEX(.id)) as $original | ($span[0]|INDEX(.id)) as $spans |
[.[] as $p | $graded[$p.id] as $r | $original[$p.id].baseline as $a | $r.baseline as $b |
 $p.baseline.passes[-1] as $pass | $pass.home_entry as $e | $spans[$p.id] as $s | ($r.boundary+3) as $pos |
 {id:$p.id,wording:$r.wording,intent:$r.intent,job:$r.job,home:$r.home,boundary:$r.boundary,
 retained_pass:($p.baseline.passes|length),home_entry:$e,
 exact_opening:($pass.reply[0:$r.boundary]==$r.gold[0:$r.boundary] and $pass.reply[$r.boundary:$pos]==[617,2097,315]),
 first_wrong:{inherited:($a|{first,expected,expected_piece,actual,actual_piece}),rebase:($b|{first,expected,expected_piece,actual,actual_piece})},
 home_span:[$s.home_entry_start,$s.home_value_end],
 actual_trajectory:(if $e.rebased then [$pass.steps[$e.index:][]|{index,action,kind,form,entry,incoming_cursor,lookup_cursor,source,emitted}] else [] end),
 contiguous_value_tokens:(if $e.rebased then [range(0;$s.home_value_end-$s.home_entry_start) as $i|
 ($pass.steps[$e.index+$i].source==$s.home_entry_start+$i and $pass.reply[$e.index+$i]==$p.prompt[$s.home_entry_start+$i])]|[while(length>0 and .[0];.[1:])]|length else 0 end),
 inherited_reply:$a.text,rebase_reply:$b.text,exact:[$a.exact,$b.exact]}]
