# Static population of the real runner schema. No field is model evidence.
def state($count):
  {tokens_seen:$count,carry:[[12,0,-1,0]],
    shift_hist:[[range(12)]]};
def arm($prefix;$own;$other;$winner):
  {before:state(($prefix | length) - 1), after:state($prefix | length),
   own:{token:$own}, other:{token:$other},
   first:{greedy_token:$winner,greedy_coarse:0,greedy_fine:0,
     hidden_q15:[0,0,0,0],coarse_scores:[range(64)|0],pkm_slots:[[1,2,3,4]]},
   greedy_fine_score_q15:0,emitted:[$winner],
   hit_eos:($winner == 1), eos_token:(if $winner == 1 then 1 else null end),
   stop_reason:(if $winner == 1 then "eos" elif $winner == 0 then "invalid_bos" else "cap" end)};
. as $p
| ($p.a.prefix == $p.b.prefix) as $sham
| (if $mode == "late" then 33 elif $mode == "bos" then 0 else 1 end) as $stop
| (if $sham then $stop elif $mode == "early" then 1 else $p.b.expected[0] end) as $continue
| arm($p.a.prefix; $p.a.expected[0]; $p.b.expected[0]; $stop) as $a
| arm($p.b.prefix; $p.b.expected[0]; $p.a.expected[0]; $continue) as $b
| {pair_id,a:{row:$p.a,before:$a.before,native:$a},
   b:{row:$p.b,before:$b.before,native:$b}}
