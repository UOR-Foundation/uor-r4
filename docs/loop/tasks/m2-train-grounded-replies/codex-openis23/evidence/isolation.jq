def n(f): map(select(f)) | length;
def counts:
 {rows:length,reached:n(.reached),reader_prompt_same:n(.reader_prompt_same),
  common_prefix:n(.prefix),untouched_non_target:n((.reached|not) and .unchanged),
  comparable_native_copy:n(.native_from_current_question),verified_original_successor:n(.verified_from_job),
  matched_control_native_steps:n(.control_steps),matched_control_retry_decision:n(.control_retry),
  native_retries:n(.native_retry),verified_retries:n(.verified_retry),rival_retries:n(.rival_retry)};
($native[0]|INDEX(.id)) as $b|($rival[0]|INDEX(.id)) as $x|($conditions[0]|INDEX(.id)) as $cond|
map(. as $v|$b[.id] as $n|$x[.id] as $w|$n.baseline.passes[0].steps[2] as $s|
 ($s.form==1223 and $n.baseline.passes[0].reply[:2]==[2997,1541]) as $reached|
 {id,fact:$cond[.id].fact_id,question:$cond[.id].question_id,reached:$reached,
  reader_prompt_same:([$v,$n,$w]|map([.prompt,.home_locator])|unique|length==1),
  prefix:([$v,$n,$w]|map(.baseline.passes[0].steps[:2])|unique|length==1),
  unchanged:([$v,$n,$w]|map(.baseline)|unique|length==1),
  control_steps:([$n,$w]|map([.baseline.passes[].steps])|unique|length==1),
  control_retry:($n.baseline.empty_read_retry==$w.baseline.empty_read_retry),
  native_from_current_question:($reached and $s.source!=null and $s.source>=$n.home_locator.current_user[0] and $s.emitted==2016),
  verified_from_job:($reached and $v.baseline.passes[0].steps[2].emitted==435 and
   $v.baseline.passes[0].steps[2].source==($cond[.id].job_entry_start-1)),
  native_retry:$n.baseline.empty_read_retry,rival_retry:$w.baseline.empty_read_retry,verified_retry:$v.baseline.empty_read_retry})|
{overall:counts,by_question:group_by(.question)|map({q:.[0].question,counts:counts})}
