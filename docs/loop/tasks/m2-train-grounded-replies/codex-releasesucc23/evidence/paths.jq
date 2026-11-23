.[] | {id, passes:[.baseline.passes[] |
 .role_handoff.pending_action as $a | $a.reader_inference.consumption.index as $i |
 {index:$i,read:$a.reader_inference.consumption.consumed_bit,
 reader:$a.reader_inference,period:$a.opportunity.second_period,
 pre:(if $i!=null then .steps[:$i] else .steps end)}]}
