# Grading-only reference at the first step unavailable after 21 emitted tokens.
# A wrong earlier emitted token must still be located against the actual trace.
def need($ok;$why): if $ok then . else error($why) end;
21 as $cap |
[.[] | . as $r | (.gold|length) as $length |
 need($r.gold[-1]==1 and ($r.gold|indices([1]))==[($length-1)] and
      $r.gold[:($r.prefix|length)]==($r.job+$r.home) and $r.prefix[-1]==16 and
      $length>0 and $length<=48; "invalid ordinary reference") |
 {id:.id,owed:.owed,terminal_action:.terminal_action,cap:$cap,gold_length:$length,
  eos_index:($length-1),first_home_period_index:((.prefix|length)-1),
  gold_fits_cap:($length<=$cap),
  first_missing_index_if_exact_capped:(if $length>$cap then $cap else null end),
  first_missing_token_if_exact_capped:.gold[$cap]}]
| need(length==128 and (map(.id)|unique|length)==128 and
       any(.[];.gold_length<21) and any(.[];.gold_length>21) and
       all(.[];(.first_missing_token_if_exact_capped==null)==.gold_fits_cap);
       "cap references lack meaningful coverage")
