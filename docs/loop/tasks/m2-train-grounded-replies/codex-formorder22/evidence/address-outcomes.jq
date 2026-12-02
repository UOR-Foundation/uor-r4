($spans[0]|INDEX(.id)) as $s |
map(. as $p | $s[$p.id] as $t |
 {id,pair,intent,ending,terminal_address:$t.terminal_address,terminal_token:$t.terminal_token,
  arms:[("native","reversed") as $arm | ("first","returned") as $pass |
  .[$arm][$pass] as $r | $r.order.winner as $w |
  {arm:$arm,pass:$pass,lookup:$r.scope.index,physical_slot:$w.slot,original_slot:$w.original_slot,entry:$w.entry,
   addressed_question_ending:($w.source==$t.terminal_address and $r.scope.read.source==$t.terminal_address
      and $w.token==$t.terminal_token and $r.scope.read.emitted==$t.terminal_token),
   released:$r.release_verified,wrong:$r.first_wrong.index,exact:$r.exact,terminal:$r.terminal} ]})
