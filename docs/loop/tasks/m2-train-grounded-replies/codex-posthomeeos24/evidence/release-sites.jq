def region($r;$i):
  if $i==null then "no source address"
  elif $i==$r.sources.home.period+1 then "first prompt token after home period"
  elif $i>=$r.sources.home.start and $i<=$r.sources.home.period then "original home span"
  elif $i>=$r.sources.job.start and $i<=$r.sources.job.period then "original job span"
  elif $i>=($r.prompt|length) then "current generated reply"
  elif $i>=($r.first_prompt|length) and $i<(($r.first_prompt|length)+($r.first_reply|length)) then "prior assistant reply"
  elif any($r.user_ranges[]; .[0]<=$i and $i<.[1]) then "user turn"
  else "other prompt token" end;
def hist(f): map(f)|group_by(.)|map({value:.[0], n:length})|sort_by(-.n,.value);
($ref[0].rows | INDEX(.id)) as $refs | ($raw[0].rows | INDEX(.id)) as $traces |
[.rows[] | select(.returned.two_copies) | . as $row | $refs[.id] as $r |
  $traces[.id].passes[-1] as $p | (.returned.home_period_output+1) as $i | $p.steps[$i] as $step |
  ($p.post_home_receipt//{}) as $receipt |
  {id,pair,action,wording,job,home,job_text:$r.sources.job.value,home_text:$r.sources.home.value,
   offset:$i,expected:$r.expected[$i],word:.returned.home_next_text,token:$p.reply[$i],
   source:$step.source,region:region($r;$step.source),form:$step.form,writer_action:$step.action,
   incoming_cursor:$step.incoming_cursor,lookup_cursor:$step.lookup_cursor,
   armed:$step.release_armed,release_pending:$step.release_pending,
   status:$receipt.status,selected_layer:$receipt.selected_layer,selected_slot:$receipt.selected_slot,
   selected_count:$receipt.selected_count,donor_pair_key:$receipt.donor_pair_key,
   receipt_index:$receipt.index,terminal:$p.terminal}] as $sites |
{by_action:($sites|group_by(.action)|map({action:.[0].action,n:length,
   outcomes:hist([.word,.region,.form,.writer_action,.status,.selected_layer])})),
 examples:($sites|group_by([.action,.word,.region,.status])|map(sort_by(.id)|.[0]))}
