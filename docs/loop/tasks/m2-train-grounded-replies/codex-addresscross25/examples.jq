def brief:
  if .==null then null else
    {exact,stop,first_wrong,opening,connector,first_value,
     after_home:(.at_decision| if .==null then null else {opener,job,connector,first_value} end),
     events:[.events[] | {at,
       early:(.anchor|if .==null then null else {decision,refusal,ordinary,native_role,selected_source,selected_role,question,declaration} end),
       release:(.release|if .==null then null else {decision,action,job_source_correct,home_source_correct,prefix_exact,selected} end),
       successor:(.successor|if .==null then null else {decision,reason,opener,proposed,selected,emitted,terminal} end)}]}
  end;
($reference[0]|.[0].wording as $wording|map(select(.fact==0 and .wording==$wording))|INDEX(.id)) as $example |
select($example[.id]!=null) | {id,arm,completion,order:.declaration_order_label,wording,expected:$example[.id].expected_text,
   loci,first:(.first|brief),returned:(.[.returned]|brief)}
