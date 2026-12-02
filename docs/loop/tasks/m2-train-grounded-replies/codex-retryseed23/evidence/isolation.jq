def n(f): map(select(f))|length;
def event: .baseline.passes[1].home_entry;
def steps: [.baseline.passes[].steps];
def summary:
 {rows:length,retries:n(.retry),target_entries:n(.reached),same_prompt_and_read:n(.read_equal),
  same_full_first_attempt:n(.first_equal),same_retry_decision:n(.retry_equal),same_prefix_or_whole_retry:n(.prefix_equal),
  native_vs_wrong_steps_equal:n(.wrong_steps_equal),native_vs_wrong_output_equal:n(.wrong_reply_equal),
  verified_entry_at_original:n(.verified_address),verified_through_period:n(.verified_period),
  reached_native_first_at_foil:n(.native_foil),wrong_returned_first_at_foil:n(.wrong_foil)};
($conditions[0]|INDEX(.id)) as $c | ($native[0]|INDEX(.id)) as $n | ($rival[0]|INDEX(.id)) as $w |
map(. as $v|$n[.id] as $b|$w[.id] as $x|$c[.id] as $t|
     ($b|event) as $e| ($b.baseline.empty_read_retry and $e.action=="non_next") as $eligible |
     (if $eligible then $e.index else null end) as $i | $v.home_locator.admitted_start as $start |
     $v.home_locator.candidate.value_end as $end |
 if [$v,$b,$x]|any(.==null) then error("missing arm") else
 {id,fact:$t.fact_id,question:$t.question_id,terminal:$t.terminal_action,competitor:$t.competitor,
  retry:$b.baseline.empty_read_retry,reached:$eligible,read_equal:([$v,$b,$x]|map([.prompt,.home_locator])|unique|length==1),
  first_equal:([$v,$b,$x]|map(.baseline.passes[0])|unique|length==1),
  retry_equal:([$v,$b,$x]|map([.baseline.empty_read_retry,(.baseline.passes|length)])|unique|length==1),
  prefix_equal:([$v,$b,$x]|map(if $eligible then .baseline.passes[1].steps[:$i] else steps end)|unique|length==1),
  wrong_steps_equal:(($b|steps)==($x|steps)),wrong_reply_equal:($b.baseline.reply==$x.baseline.reply),
  verified_address:($eligible and $v.baseline.passes[1].steps[$i].source==$start),
  verified_period:(if $eligible then ($v.baseline.passes[1].steps[$i:($i+$end-$start+1)]|map(.source))==[range($start;$end+1)]
     and $v.baseline.passes[1].steps[$i+$end-$start].emitted==16 else false end),
  native_foil:($eligible and $b.baseline.passes[1].steps[$i].source==$t.foil_entry_start),
  wrong_foil:($eligible and $x.baseline.passes[1].steps[$i].source==$t.foil_entry_start)}
 end) |
{overall:summary,by_fact_question:(group_by([.fact,.question])|map({fact:.[0].fact,question:.[0].question,counts:summary}))}
