# A read-only check of the already-generated token at the repeat pointer's
# successor. All addresses and prefix IDs come from the actual attempted reply.
def inspect($pass):
  . as $row | .[$pass] as $a | $a.decision as $d |
  select($row.completion=="continue" and $d.prior_exact==true and $d.physical_home==true and
         $d.action.decision=="selected" and $d.action.action=="repeat") |
  $d.observed_reads[0].address as $source |
  (if $source==null then null else $source - $row.prompt_tokens end) as $offset |
  {id,pair,arm,pass:$pass,choice_offset:$d.offset,opener_id:$d.actual,opener_source:$source,
   at_first_generated_token:($offset==0 and $d.actual==$d.prefix[0]),
   successor_source:(if $offset!=null and $offset>=0 and ($offset+1)<($d.prefix|length)
       then $source+1 else null end),
   successor_id:(if $offset!=null and $offset>=0 and ($offset+1)<($d.prefix|length)
       then $d.prefix[$offset+1] else null end),
   next_emitted:$d.following[1],first_wrong:$a.wrong,
   exhausted_immediately:($a.termination=="reader_exhausted" and ($a.steps==$d.offset+1)),
   expected_at_missing_position:$a.wrong.expected};
[.[]|inspect("first"),inspect("returned")] as $observed |
{by_arm_and_attempt:($observed|group_by([.arm,.pass])|map({arm:.[0].arm,attempt:.[0].pass,issued:length,
   physically_authenticated:map(select(.at_first_generated_token))|length,
   required_successor_was_present:map(select(.successor_id!=null and .successor_id==.expected_at_missing_position and
     .first_wrong.offset==.choice_offset+1))|length,
   exhausted_immediately:map(select(.exhausted_immediately))|length})),
 observations:$observed}
