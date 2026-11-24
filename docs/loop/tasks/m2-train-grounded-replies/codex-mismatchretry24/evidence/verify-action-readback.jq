# A paired scoring check independent of the writer's verb parse and saved action.
($packet[0]|INDEX(.id)) as $labels |
[.[] | .id as $id | $labels[$id] as $w | $w.decision as $k |
 .baseline.passes | to_entries[] | .key as $j | .value as $p |
 ($w.gold[$k] | if .==1 then "stop" elif .==617 then "home" else error("no paired decision") end) as $asked |
 ($p.steps[$k] | if .emitted==1 and .action=="native_eos" then "stop" elif .emitted==617 and .action=="released" then "home" else error("no physical terminal action") end) as $actual |
 (if $actual==$asked then "match" else "mismatch" end) as $status |
 ($arm|startswith("persistent") or (startswith("transient") and $j==0)) as $swap |
 if ($asked!=$w.terminal or $p.reply[$k]!=$p.steps[$k].emitted or $p.terminal!="eos" or $p.reply[-1]!=1 or
     $p.terminal_check.requested!=$asked or $p.terminal_check.executed!=$actual or $p.terminal_check.status!=$status or
     $p.terminal_check.complete!=true or ($p.terminal_swap!=null)!=$swap or
     ($swap and ($p.terminal_swap.original!=$asked or $p.terminal_swap.effective!=$actual or $p.terminal_swap.index!=$k)) or
     ($p.mismatch_retry!=null and ($p.mismatch_retry.verified_mismatch!=($status=="mismatch") or $p.mismatch_retry.check_status!=$status)))
 then error("physical terminal action or checker mismatch "+$id+" attempt "+($j+1|tostring)) else
 {attempt:($j+1),status:$status,swap:$swap} end] |
 {arm:$arm,attempts:length,matched:(map(select(.status=="match"))|length),
  discrepancies_flagged:(map(select(.status=="mismatch"))|length),swaps:(map(select(.swap))|length)}
