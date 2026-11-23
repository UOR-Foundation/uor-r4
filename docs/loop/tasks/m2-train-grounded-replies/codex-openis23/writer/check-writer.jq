def ensure($test;$message): if $test then . else error($message) end;
def no_offer: del(.baseline.passes[].job_open);
($design[0]|INDEX(.id)) as $d | ($refs[0]|INDEX(.id)) as $ref |
.[1] as $v | .[2] as $r | .[0] | ensure(length==8 and ($v|length)==8 and ($r|length)==8;"panel size") |
to_entries | map(.key as $i | .value as $n | $v[$i] as $s | $r[$i] as $f | $d[$n.id] as $c |
  $n.baseline.passes[0] as $np | $s.baseline.passes[0] as $sp |
  $f.baseline.passes[0].job_open as $fail | $sp.job_open as $pass |
  ensure($n.id==$s.id and $s.id==$f.id and $f.id==$c.id;"ids") |
  ensure(($f|no_offer)==$n;"wrong source changed native behavior") |
  ensure(all($s.baseline.passes[1:][];.job_open==null);"retry intervention") |
  if $np.steps[2].form==1223 then
    ($c.job_entry_start-1) as $source |
    ensure($np.reply[:2]==[2997,1541] and $sp.steps[:2]==$np.steps[:2] and
      $sp.steps[2].proposal_raw==$np.steps[2].proposal_raw;"opening or proposal") |
    ensure($pass.status=="latched" and $pass.source_verified and $pass.expected_source==$source and
      $pass.offered_source==$source and $pass.offered_token==435 and
      $sp.steps[2].action=="job_open_successor" and $sp.steps[2].entry==[3,0,0,0,0] and
      $sp.steps[2].source==$source and $sp.steps[2].emitted==435 and $sp.steps[3].incoming_cursor==$source and
      $sp.steps[3].lookup_cursor==$source and $n.prompt[$source-1:$source+1]==[1541,435];"source or cursor") |
    ensure($pass.native_token==$np.steps[2].stock_token and $pass.native_source==$np.steps[2].stock_source;"proposal trace") |
    ensure(if $packet=="old-" then $fail.status=="rival_unavailable" and $fail.offered_source==null
      else $fail.status=="wrong_address" and $fail.offered_source >= $c.current_user[0] and
      $fail.offered_source < $c.current_user[0]+12 and $fail.offered_source!=$source and
      $n.prompt[$fail.offered_source]==435 and $fail.offered_token==$pass.offered_token end;"foil validation") |
    {id:$n.id,stop:$c.terminal_action,reached:true,source:$source,foil:$fail.offered_source}
  else
    ensure($s==$n and $f==$n;"outside gate changed") |
    {id:$n.id,stop:$c.terminal_action,reached:false}
  end + {native_first_exact:($np.reply==$ref[$n.id].gold),verified_first_exact:($sp.reply==$ref[$n.id].gold),
    native_final_exact:($n.baseline.passes[-1].reply==$ref[$n.id].gold),
    verified_final_exact:($s.baseline.passes[-1].reply==$ref[$n.id].gold),
    native_retried:$n.baseline.empty_read_retry,verified_retried:$s.baseline.empty_read_retry}
) | ensure(any(.[];.reached) and any(.[];.reached|not);"missing finite gate strata")
