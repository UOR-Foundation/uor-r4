def freq(f):group_by(f)|map({k:(.[0]|f),n:length});
(map(INDEX(.id))) as $data | [.[0][] |
  [.id,.cohort,.stop] as [$id,$cohort,$stop] |
  [$data[]|.[$id].passes[-1]] as [$b,$v,$h,$both,$w,$ad] |
  {id:$id,cohort:$cohort,stop:$stop,job,home,source:$b.source,crossed:$b.crossing,
   gate:$b.i,period:$b.period,bad:$b.wrong,exact:$b.physical,bit:$b.read,applied:$b.applied,
   decision:$both.receipt.decision,blockbad:$v.wrong,blocktoken:$v.actual,blockfinal:$v.receipt.final,
   handbad:$h.wrong,handtoken:$h.actual,handfinal:$h.receipt.final,
   bothbad:$both.wrong,bothtoken:$both.actual,bothfinal:$both.receipt.final,
   wrongbad:$w.wrong,wrongtoken:$w.actual,wrongfinal:$w.receipt.final,
   bothdest:$both.receipt.destination,wrongdest:$w.receipt.destination,
   after_block:$v.receipt.after_block,addressbad:$ad.wrong,addresstoken:$ad.actual,addressfinal:$ad.receipt.final,addressafter:$ad.receipt.after_block,protected:$both.receipt.protected_fact,
   active_block:$v.receipt.block_applied,active_hand:$h.receipt.destination_applied,
   active_both:$both.receipt.destination_applied,entry:$b.entry,native_form:$b.form}] as $rows |
($rows|map(select(.cohort=="bound"))) as $bound |
{bound_triggers:($bound|freq([.crossed,.active_block,.active_hand,.active_both])),
 crossed:($bound|map(select(.crossed))|freq([.decision,.stop,.bad[1],.blocktoken,.addresstoken,.handtoken,.bothtoken,.wrongtoken])),
 after_combined_errors:($bound|map(select(.bothbad!=null))|freq([.bothbad[1],.bothbad[2],(.bothbad[0]-.gate)])),
 foil:($bound|map(select(.wrongdest.status=="wrong_address")) |
 {count:length,all_same:all(.[]; .wrongdest.same_token and .wrongdest.proposed_source!=.wrongdest.expected_source),
   applied_block:map(select(.active_block))|length}),
 witness_rows:($rows|map(select(.cohort=="preserved_successor"))|freq([.protected,.active_block,.active_hand,.exact,(.bothbad==null)])),
 examples:([first($bound[]|select(.crossed and .decision=="repeat" and .wrongdest.status=="wrong_address")),
  first($bound[]|select(.crossed and .decision=="verified_false" and .stop=="stop")),
  first($bound[]|select(.crossed and .decision=="verified_false" and .stop!="stop")),
  first($rows[]|select(.protected)),first($bound[]|select(.exact and .bothbad!=null))]|map(select(.!=null)))}
