def hist:group_by(.)|map({value:.[0],n:length});
def cause($p):
 if $p.exact then "exact"
 elif ($p.opener_ok|not) then "wrong opening token"
 elif ($p.slots[0].physical|not) then "first sentence/physical span"
 elif ($p.first_two|not) then "second sentence/physical span"
 elif ($p.branch_ok|not) then "next action after two"
 elif $p.terminal_detail!=null and $p.terminal_detail.next[0].emitted==617 and $p.wrong[0]==$p.terminal_detail.index+1 and $p.wrong[1:]==[2097,null] then "exhausted after terminal home opener"
 else "later output" end;
[("current","bound","correct","swapped") as $a|map(. as $r|.arms[$a][-1] as $p|
 {id,order,mention_first,wording,owed,terminal_action,cause:cause($p),wrong:$p.wrong,wrong_step:$p.wrong_step,terminal:$p.terminal,pending_bit:$p.pending.bit,
  pending_status:$p.pending.inference.status,physical_two:$p.first_two,terminal_index:$p.terminal_detail.index,home_gate:$p.terminal_detail.gate,
  actual_first:$p.opening_role,legacy:$p.first_role.inferred})|
 {arm:$a,causes:map(.cause)|hist,by_order:map([.order,.mention_first,.cause])|hist,by_action:map([.owed,.terminal_action,.pending_bit,.cause])|hist,
 examples:group_by([.order,.mention_first,.cause,.owed,.terminal_action])|map(.[0])}]
