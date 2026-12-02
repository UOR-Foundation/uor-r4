# Ladder::next_read returns a winning prior copy address in addition to the Named output.
# Reconstruct the suffix match directly in the causal tape known at the post-period decision.
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def role_at($at;$base;$w):
  if $at==null then "no winning copy address"
  elif $at==$base+$w.first_period+1 then "first home opener after first job"
  elif $at==$base+$w.home_period+1 then "third job opener after first home"
  elif $at>=$base then "other generated position"
  elif any($w.user_ranges[]; .[0]<=$at and $at<.[1]) then "original user turn"
  else "other prompt position" end;
($ref[0].rows|INDEX(.id)) as $refs | ($raw[0].rows|INDEX(.id)) as $observed |
[.[]|select(.action=="job")|. as $x | $refs[.id] as $w | $observed[.id] as $r |
 ($w.prompt|length) as $b | ["first","returned"][] as $stage |
 $x[$stage].spans[$role] as $span | select($span.armed_at_period==true) |
 (if $stage=="first" then $r.passes[0] else $r.passes[-1] end) as $p |
 ($span.period.offset+1) as $index |
 first($p.job_value_entry_receipt.lookups[]?|select(.index==$index)) as $next |
 ($w.prompt+$p.reply[:$index]) as $tape | ($tape|length) as $end |
 $next.native_floor as $floor | $next.ladder_winner as $ladder | $ladder.ladder_copy_source as $source |
 if ($floor|type)!="number" then error("missing native floor "+$x.id) else . end |
 (if $end-$floor<3 then null else
   [range($floor+1;$end-1) as $j | select($tape[$j-1]==$tape[$end-2] and $tape[$j]==$tape[$end-1])|$j+1]|last end) as $recomputed |
 if $source!=null and ($recomputed!=$source or $source<0 or $source>=$end or $tape[$source]!=$ladder.token) then
   error("winning copy does not reproduce the actual earlier pair or token "+$x.id)
 else {id:$x.id,pair:$x.pair,stage:$stage,offset:$index,source_period:$span.end,reply_period:$span.period.offset,
   native_floor:$floor,native_ceiling:$next.native_ceiling,release_pending:$next.decision.release_pending,
   release_consumed:$next.decision.release_consumed,held:$next.held_winner.token,
   ladder_route:$ladder.ladder_winner,ladder_token:$ladder.token,ladder_copy_source:$source,
   copy_source_role:role_at($source;$b;$w),previous_pair:(if $source==null then null else [$source-2,$source-1] end),
   released_named_source:$next.source,actual:$next.emitted,word:$span.after_period.word,
   original_home_opener:($b+$w.first_period+1),original_repeated_job_opener:($b+$w.home_period+1)} end] as $rows |
{role:$role,rows:$rows,
 stages:($rows|group_by(.stage)|map({stage:.[0].stage,total:length,
   result:hist([.ladder_route,.copy_source_role,.word,.released_named_source,.release_pending,.release_consumed])}))}
