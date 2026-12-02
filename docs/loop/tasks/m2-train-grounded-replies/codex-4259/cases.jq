def slimread: if .==null then null else
  {token,address,physical_address,ladder_selected_address,copy:.native_copy,effective:.effective_read,cursor} end;
def unit: if .==null then null else
  {role,value,output_start,expected_addresses,rival_address,entry,prefix_exact_through_opener,
   through_period,physical_exact_entry,physical_through_period,
   addresses:[.reads[].address],physical:[.reads[].physical_address],tokens:[.reads[].token],
   transitions:[.reads[].cursor.transition],connector:(.connector|slimread),first:(.reads[0]|slimread)} end;
def attempt($grade;$steps;$receipt;$d):
  {exact:$grade.exact,stop:$grade.stop,steps:$grade.steps,
   wrong:($grade.first_wrong|if .==null then null else
      {offset,expected,actual,expected_piece,actual_piece,reason,source:.selected.physical_address,
       effective:.selected.address,copy:.selected.native_copy} end),
   third:($grade.units[2]|unit),fourth:($grade.units[3]|unit),
   second_clean:($grade.units[1].physical_through_period==true and $grade.units[1].prefix_exact_through_opener==true),
   decision:($grade.decision|if .==null then null else {offset,actual,expected,previous_prefix_exact,followed_intent,
      read:(.read|slimread)} end),
   at_boundary:($grade.ids| if $d==null then [] else .[$d:$d+5] end),
   entry:($receipt.entry // ([$steps[]?|.repeat_value_entry|select(.!=null)]|last)),
   release:($receipt.release // ([$steps[]?|.third_release_action|select(.!=null)]|last)),
   end_receipt:($receipt|if .==null then null else {end,steps} end)};
($raw|INDEX(.id)) as $records|.[]|
. as $row|$records[$row.id].record.turns[1].question_reader_trace as $trace|
{ id,pair,order,completion,wording,fact,horizon,decision_offset,expected_text,
  reached:.grade.reached,retry:.grade.retry,earlier:.grade.earlier_reply,
  first:attempt(.grade.first;$trace.first;$trace.repeat_value_attempts.first;.decision_offset),
  returned:attempt(.grade.returned;($trace.retry//$trace.first);
      (if $trace.retry!=null then $trace.repeat_value_attempts.retry else $trace.repeat_value_attempts.first end);.decision_offset)}
