# Compare the independent paired runs by immutable id. Do not pool repeat attempts.
($native[0]|INDEX(.id)) as $n | ($rival[0]|INDEX(.id)) as $w |
[.[] as $v | $n[$v.id] as $b | $w[$v.id] as $c |
 if $b==null or $c==null then error("unmatched "+$v.id) else
 {id:$v.id,
  same_prompt:($b.prompt==$v.prompt and $b.prompt==$c.prompt),
  same_reader:($b.home_locator==$v.home_locator and $b.home_locator==$c.home_locator),
  same_first_steps:(($b.baseline.passes[0].home_handoff.event.index) as $i |
   $v.baseline.passes[0].home_handoff.event.index==$i and $c.baseline.passes[0].home_handoff.event.index==$i and
   ([$b,$v,$c]|map(if $i==null then .baseline.passes[0].steps else .baseline.passes[0].steps[:$i] end)|unique|length==1)),
  control_reply_equal:($b.baseline.reply==$c.baseline.reply),
  control_steps_equal:([$b,$c]|map([.baseline.passes[].steps])|unique|length==1),
  counts:([$b,$v,$c]|map(.baseline.passes|length))} end] |
{rows:length,prompt_equal:map(select(.same_prompt))|length, reader_equal:map(select(.same_reader))|length,
prefix_equal:map(select(.same_first_steps))|length,control_reply_equal:map(select(.control_reply_equal))|length,
control_steps_equal:map(select(.control_steps_equal))|length, attempt_counts:(group_by(.counts)|map({counts:.[0].counts,n:length}))}
