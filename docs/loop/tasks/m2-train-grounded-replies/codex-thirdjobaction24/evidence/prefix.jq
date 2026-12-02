def require($ok;$why): if $ok then . else error($why) end;
def plain: del(.passes[].third_job_action_receipt);
def n(f): map(select(f))|length;
($prior[0].rows|INDEX(.id)) as $pp | ($stop[0].rows|INDEX(.id)) as $ss |
($home[0].rows|INDEX(.id)) as $hh | ($ref[0].rows|INDEX(.id)) as $refs |
(map(.id)|sort) as $ids | require($ids==($pp|keys) and $ids==($ss|keys) and $ids==($hh|keys);"arm identities differ") |
[.[]|. as $n | $pp[.id] as $p | $ss[.id] as $s | $hh[.id] as $h | $refs[.id] as $w | ($w.third_period+1) as $b |
 require((plain)==$p;"native differs from predecessor "+.id) |
 require(all([$s,$h][]; .passes[0].steps[:$b]==$n.passes[0].steps[:$b] and
    .passes[0].job_opener_receipt==$n.passes[0].job_opener_receipt and
    .passes[0].job_successor_receipt==$n.passes[0].job_successor_receipt);
    "pre-release raw or job connector changed "+.id) |
 {id,pair:$w.pair,action:$w.release_action,native_matches:true,prefix_matches:true,
   prefix_ids:$n.passes[0].reply[:$b],b:$b,real_job_period:$n.passes[0].steps[$b-1].source,
   native:$n.passes[0].steps[$b].emitted,hold_stop:$s.passes[0].steps[$b].emitted,hold_home:$h.passes[0].steps[$b].emitted}] as $rows |
{rows:($rows|length),native_matches:($rows|n(.native_matches)),first_prefix_matches:($rows|n(.prefix_matches)),
 pairs:($rows|group_by(.pair)|{n:length,identical_prefix_tokens:n(length==2 and .[0].prefix_ids==.[1].prefix_ids),
   same_native_on_both:n(length==2 and .[0].native!=null and .[1].native==.[0].native),
   same_const_stop_on_both:n(length==2 and .[0].hold_stop!=null and .[1].hold_stop==.[0].hold_stop),
   same_const_home_on_both:n(length==2 and .[0].hold_home!=null and .[1].hold_home==.[0].hold_home)})}
