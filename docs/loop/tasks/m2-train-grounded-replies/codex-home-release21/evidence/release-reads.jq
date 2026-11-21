($grade[0].rows|INDEX(.id)) as $g |
[.[] | . as $row | $row.baseline.passes[-1] as $p | $p.home_release_lookup as $l | $p.home_span as $span | $g[$row.id] as $r |
 {id,intent:$r.intent,wording:$r.wording,policy:$policy,
 entry:$p.home_entry.index,source_start:$span.start,span_stop:$span.stop,period_index:$span.period_index,period_source:$span.period_source,
 released:$span.release_index,lookup_outcome:$l.outcome,
 rows_present:([$l.rows[]?|select(.present)]|length),
 answer_rows_present:([$l.rows[]?|select(.present and .stage=="answer")]|length),
 eligible_eos_slots:([$l.rows[]?|select(.stage=="answer")|.entries[]?|select(.token==1 and .status=="qualified")]|length),
 winner:$l.winner,after:(if $span.period_index!=null then
   ($p.steps[$span.period_index+1] | if .==null then null else {index,emitted,source,kind,form,entry,incoming_cursor,lookup_cursor} end) else null end),
 span_events:($span.events//[])}]
