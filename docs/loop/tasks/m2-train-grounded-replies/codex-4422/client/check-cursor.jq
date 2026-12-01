# Apply to one raw ordinary JSON record.
. as $row
| .p4_extract_interval.span as $span
| if $span == null then
    all(.p4_steps[]; has("span_commit") | not)
  else
    ($span.start >= 0 and $span.start < $span.end and $span.end <= (.prompt_ids|length))
    and (.generated_ids == (.prompt_ids[$span.start:$span.end] + [1]))
    and .stop == "eos"
    and (.p4_steps|length) == (.generated_ids|length)
    and all(range($span.start; $span.end);
      . as $pos
      | $row.p4_steps[$pos-$span.start].span_commit as $step
      | $step.event=="copy" and $step.commit=="copy" and
        $step.source_pos==$pos and $step.source_id==$row.prompt_ids[$pos] and
        $step.committed_id==$row.prompt_ids[$pos])
    and (.p4_steps[-1].span_commit as $stop
         | $stop.event=="verified_end" and $stop.commit=="supplied_stop" and
           $stop.start==$span.start and $stop.cursor==$span.end and $stop.end==$span.end and
           $stop.committed_id==1)
  end
