def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def category($w;$a):
  if $a==null then "no address"
  elif $a>=$w.sources.job.start and $a<=$w.sources.job.period then "original job"
  elif $a>=$w.sources.home.start and $a<=$w.sources.home.period then "original home"
  elif $a>=($w.prompt|length) then "current assistant reply"
  elif $a>=($w.first_prompt|length) and $a<(($w.first_prompt|length)+($w.first_reply|length)) then "previous assistant reply"
  elif any($w.user_ranges[];.[0]<=$a and $a<.[1]) then "user turn"
  else "other prompt token" end;
($raw[0].rows|INDEX(.id)) as $streams | ($ref[0].rows|INDEX(.id)) as $refs |
[.rows[]|select(.action=="job")| . as $obs | $streams[.id] as $x |$refs[.id] as $w |
  $x.passes[-1] as $ret | $ret.steps[($obs.returned_wrong.offset//0)] as $s |
  {id,pair,wording,job_text,home_text,retries,steps,
   first_wrong,returned_wrong,first_phase:.first_wrong.phase,ret_phase:.returned_wrong.phase,
   terminal:.returned.terminal,first_terminal:.first.terminal,
   exhausted_at_successor:.first.successor_exhausted,carried_address:.first.exhausted_cursor_is_opener,
   successor_inside_prompt:.first.exhaustion_next_inside_native_prompt,
   first_receipt:.first.opener_receipt,first_opener:.first.your,first_succ:.first.job,
   first_exhaustion:.first.exhaustion,first_retry_reason:.first.exhaustion_retry.reason,
   retry_policy:$x.passes[0].retry_policy,returned_receipt:.returned.opener_receipt,
   returned_two_copies:.returned.two_copies,first_two_copies:.first.two_copies,
   returned_wrong_form:$s.form,returned_wrong_entry:$s.raw[16:21],returned_wrong_action:$s.action,
   returned_wrong_source_region:category($w;$s.source)}] |
{n:length,retry_rows:(map(select(.retries>0))|length),
 first_error:hist([.first_phase,.first_wrong.expected_text,.first_wrong.got_text,.first_terminal]),
 returned_error:hist([.ret_phase,.returned_wrong.expected_text,.returned_wrong.got_text,.terminal]),
 retry_reason:hist([.retries,.first_retry_reason]),ret_source:hist([.returned_wrong_source_region,.returned_wrong_action,.returned_wrong_form]),
 example:(sort_by(.id)|.[0])}
