def require($x; $message): if $x then . else error($message) end;
def states: [.carry_i32le_sha256,.shift_hist_i32le_sha256];
def cell($id): ($perm[0].vocab_perm[$id] / 64 | floor);
($ARGS.named.position_count // 144) as $count | $teacher[0] as $t | $grade[0].arms[]|select(.arm==$arm)|
require(.receipt.checkpoint_sha256==$t.checkpoint_sha256 and $t.all_gpu_feature_words_state_and_winners_match
  and $t.prefixes==$count and ($t.teacher|length)==$count and ($joins|length)==$count
  and ($perm[0].vocab_perm|sort)==[range(4096)];"incomplete or unverified input") |
.rows as $rows | [$joins[] as $j |
  $rows[$j.id] as $r | $t.teacher[$j.request] as $score |
  $features[$j.request] as $f | $ordinary[$j.id] as $o |
  require($r.id==$j.id and $o.id==$r.id and $score.request==$j.request and $f.id==$j.request
    and $score.target==$r.target[$j.offset] and $score.target==$j.target and $score.winner==$f.winner;
    "conditional join differs from target or feature winner") |
  ($j.offset as $i | $o.emitted[:$i]==$r.target[:$i]) as $same_prefix |
  require(($same_prefix|not) or ($o.emitted[$j.offset]==$score.winner and
    ($o.state_boundaries[$j.offset]|states)==($f|states));"free and conditional elections disagree on identical history") |
  {id:$r.id,cohort:$r.cohort,offset:$j.offset,win:($score.target==$score.winner),rank:$score.rank,
   at_first_error:($r.measure.first_wrong.index==$j.offset),
   at_discriminating_site:($r.distinguishing.index==$j.offset),on_actual_prefix:$same_prefix,
   election:(if $score.target==$score.winner then "target" elif cell($score.target)!=cell($score.winner)
       then (if $score.coarse_gap==0 then "coarse_tie" else "coarse_outranked" end)
       else (if $score.fine_gap==0 then "fine_tie" else "fine_outranked" end) end),
   target:$score.target,winner:$score.winner,coarse_gap:$score.coarse_gap,fine_gap:$score.fine_gap}
] as $sites |
{arm:$arm,checkpoint_sha256:$t.checkpoint_sha256,validated_sites:($sites|length),
 actual_prefix_cross_checks:([$sites[]|select(.on_actual_prefix)]|length),
 by_cohort:($sites|group_by(.cohort)|map({cohort:.[0].cohort,positions:length,
   conditional_wins:([.[]|select(.win)]|length),
   first_error_stage:([.[]|select(.at_first_error)]|group_by(.election)|map({key:.[0].election,value:length})|from_entries),
   first_errors:[.[]|select(.at_first_error)],
   discriminating_sites:[.[]|select(.at_discriminating_site)]}))}
