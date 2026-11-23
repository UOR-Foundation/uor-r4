def check($valid;$message): if $valid then . else error($message) end;
def witness: first(.[]|select(.id=="finite-protected-job")) // null;
($strict[0].rows|witness) as $row |
(.[0]|witness) as $prior |
($prior.baseline.passes[-1].role_handoff.pending_action.opportunity) as $gate |
($prior.baseline.passes[-1].steps[$gate.index // 0]) as $stock |
($row.prompt[$row.job_entry_start:]|index(16)) as $body_len |
($gate.second_period.source+1) as $next |
([2997,1541,435]+$row.prompt[$row.job_entry_start:($row.job_entry_start+$body_len+1)]) as $fact |
($stock.form==123 and $stock.entry==[3,0,0,0,0] and $stock.source==$next
  and $stock.stock_source==$next and $stock.emitted==2997) as $addressed |
($stock.form==1223 and $stock.entry==[1,0,0,0,2997] and $stock.source==null
  and $stock.stock_source==null and $stock.emitted==2997) as $literal |
check($row!=null and $prior.prompt==$row.prompt and $gate!=null and $gate.order=="job_first"
  and $row.prompt[$next:$next+($fact|length)]==$fact and $gate.second_period.source!=null
  and ($addressed or $literal);
  "Finite legitimate successor neither reads the exact adjacent fact nor selects its typed job opener") |
check(all(.[1:][]; (witness) as $arm |
  $arm.baseline.passes[-1].role_handoff.pending_action.release_successor as $receipt |
  $arm.baseline.steps==$prior.baseline.steps and $arm.baseline.reply==$prior.baseline.reply and
  $receipt.protected_fact==$addressed and $receipt.stock_crossing==false and
  $receipt.block_applied==false and $receipt.destination_applied==false and
  $receipt.final.source==$stock.source and $receipt.final.token==2997);
  "An arm changed the finite legitimate stock successor or its trajectory") |
{id:$row.id,observed_gate:$gate.index,original_job:$row.job_entry_start,
  authenticated_second_period:$gate.second_period.source,adjacent_fact:$next,
  result:(if $addressed then "protected_form_123_next" else "retained_native_literal" end),
  retained_source:$stock.source,retained_token:$stock.emitted,matched_arms:(length-1),
  retained_steps:($prior.baseline.steps|length)}
