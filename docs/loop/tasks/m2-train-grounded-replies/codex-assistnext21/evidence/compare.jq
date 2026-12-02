def require($ok;$why): if $ok then . else error($why) end;
def normalized: .baseline.passes |= map(del(.assistant_next) | if .post_job==null then . else del(.post_job.key_swap.mode) end);
def diff($a;$b): first(range(0;([($a|length),($b|length)]|max)) as $i|select($a[$i]!=$b[$i])|$i) // null;
($same[0]|INDEX(.id)) as $identity | ($swap[0]|INDEX(.id)) as $reciprocal | ($next[0]|INDEX(.id)) as $treatment |
map(. as $r|$r.baseline as $n | $treatment[$r.id] as $t | $n.passes[0].post_job.global_history as $key |
 (if $key==[0,0,1432216,339111936,0,0,0,1] then $reciprocal[$r.id] else $identity[$r.id] end) as $old |
 require(($old|normalized)==($r|normalized);"native differs from sealed recovered baseline") |
 require($t.prompt==$r.prompt and $t.baseline.form_route==$n.form_route;"input or routing differs") |
 {id:$r.id,native_passes:($n.passes|length),next_passes:($t.baseline.passes|length),
  changes:[$t.baseline.passes[]|. as $p|
    ([$n.passes[]|select(.empty_read==$p.empty_read)][0]) as $b |
    ($p.post_job.index) as $i |
    if $b==null then {empty:$p.empty_read,new_pass:true} else
      require($p.steps[:$i+1]==$b.steps[:$i+1] and $p.post_job==$b.post_job and
              $p.reply[:$i+1]==$b.reply[:$i+1];"difference before fixed opener") |
      {empty:$p.empty_read,first_token_difference:diff($p.reply;$b.reply),boundary:$i,
       token_delta_from_you:((diff($p.reply;$b.reply)) as $d|if $d==null then null else $d-$i end)}
    end]})
