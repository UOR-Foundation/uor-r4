# Rebuild physical instruction frame from actual prompt and the signed declaration signatures.
def instruction($t; $signatures):
  $t.role_action_trace as $trace | $t.prompt_ids as $tape |
  (reduce range($trace.user_start;$trace.user_end) as $offset
    ({start:$trace.user_start,hits:[]};
      if [1,3,16,33]|index($tape[$offset]) then
        (if $tape[$offset]==16 then
          .hits += [range(.start;$offset-2) as $i |
             $tape[$i:$i+2] as $sig |
             select($signatures|index([$sig])) | {sig:$sig,end:($offset+1)}]
         else . end) | .start=$offset+1
      else . end)) as $census |
  ([$signatures[] as $sig | [$census.hits[]|select(.sig==$sig)] | select(length==1) | .[0].end]|max) as $last |
  ([($last//$trace.user_start), ($trace.user_end-128)]|max) as $start |
  {start:$start, end:$trace.user_end, ids:$tape[$start:$trace.user_end]};
