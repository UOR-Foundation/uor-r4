def n(f):map(select(f))|length;
def check($ok;$why): if $ok then . else error($why) end;
def plain: del(.passes[].job_value_entry_receipt);
($ref[0].rows|INDEX(.id)) as $refs | ($old[0].rows|INDEX(.id)) as $previous |
($job[0].rows|INDEX(.id)) as $jobs | ($home[0].rows|INDEX(.id)) as $homes |
check((.rows|map(.id)|sort)==($previous|keys) and ($previous|keys)==($jobs|keys) and ($jobs|keys)==($homes|keys);
  "arm identity sets differ") |
[.rows[]|. as $n | $jobs[.id] as $j | $homes[.id] as $h | $refs[.id] as $w | ($w.home_period+4) as $i |
 check((plain)==$previous[.id];"native value arm differs from sealed predecessor "+.id) |
 check(all([$j,$h][]; .passes[0].steps[:$i]==$n.passes[0].steps[:$i] and
   .passes[0].job_opener_receipt==$n.passes[0].job_opener_receipt and
   .passes[0].job_successor_receipt==$n.passes[0].job_successor_receipt and
   .passes[0].post_home_receipt==$n.passes[0].post_home_receipt);
   "first copies, job opener, or native is changed "+.id) |
 check($w.pending!="stop" or all([$j,$h][]; plain==($n|plain));"stop changed "+.id) |
 {id,pair:$w.pair,action:$w.pending,
  fixed_source_less_is:($n.passes[0].steps[$i-1].raw[22]==435 and
   $n.passes[0].steps[$i-1].raw[21]==4294967295 and $n.passes[0].job_successor_receipt.status=="selected"),
  same_color:($j.passes[0].reply[$i]==$w.prompt[$w.sources.job.start] and $h.passes[0].reply[$i]==$j.passes[0].reply[$i]),
  distinct_sources:($j.passes[0].steps[$i].source==$w.sources.job.start and $h.passes[0].steps[$i].source==$w.sources.home.start),
  second_diverged:($j.passes[0].reply[$i+1]!=$h.passes[0].reply[$i+1]),
  second_matches_both:($j.passes[0].reply[$i+1]==$w.prompt[$w.sources.job.start+1] and
     $h.passes[0].reply[$i+1]==$w.prompt[$w.sources.home.start+1]),
  equal_replies:($j.reply==$h.reply)}] |
{all_rows:length,stops:n(.action=="stop"),repeats:n(.action=="job"),
 first_repeat_contrast:map(select(.action=="job"))|{n:length,fixed_source_less_is:n(.fixed_source_less_is),
   equal_color_ids:n(.same_color),distinct_correct_arm_sources:n(.distinct_sources),second_diverged:n(.second_diverged),
   second_matches_both_span_tokens:n(.second_matches_both),equal_returned_token_sequences:n(.equal_replies)}}
