def require($ok;$why): if $ok then . else error($why) end;
def strip: .rows[].passes[] |= del(.fourth_home_transfer_receipt);
def rows($arg): $arg[0].rows | INDEX(.id);
def pass($rows;$id): $rows[$id].passes[0];
def rec($p): $p.fourth_home_transfer_receipt;
def token_eos($p):
  $p.terminal=="eos" and $p.reply[-1]==1 and $p.steps[-1].action=="fourth_home_eos" and $p.steps[-1].source==null;
def physical($r;$p):
  all(range($r.third_period+4;$r.fourth_period+1); . as $i |
      $p.reply[$i]==$r.expected[$i] and $p.steps[$i].source==$r.copy[$i] and
      ($i==$r.third_period+4 or $p.steps[$i].lookup_cursor==($r.copy[$i]-1)));
null |
require(($native[0]|strip)==$prior_home[0]; "native differs from archived constant Home") |
require(all([$native_stop,$entry_stop,$eos_stop,$both_stop,$decoy_stop][]; (.[0]|strip)==$prior_stop[0]);
  "one stop arm differs from archived constant Stop") |
require(all([$native_stop,$entry_stop,$eos_stop,$both_stop,$decoy_stop][]; all(.[0].rows[].passes[]; rec(.)==null));
  "a stop arm executed a fourth-home boundary") |
([$native,$entry,$eos,$both,$decoy]|map(rows(.))) as [$n,$i,$e,$b,$d] |
[$refs[0][] | . as $r |
  pass($n;.id) as $np | pass($i;.id) as $ip | pass($e;.id) as $ep | pass($b;.id) as $bp | pass($d;.id) as $dp |
  ($r.third_period+4) as $entry_at |
  require(all([$ip,$ep,$bp,$dp][]; .steps[:$entry_at]==$np.steps[:$entry_at]); "earlier steps changed "+.id) |
  # Both members share values. Verify fourth behavior using the archival HOME reference only.
  if .release_action=="home" then
    require($bp.reply==$r.expected and token_eos($bp) and physical($r;$bp) and
      (rec($bp).token_aligned_through_period and rec($bp).physical_through_period and
       rec($bp).period_index==$r.fourth_period and rec($bp).terminal_step.entry==[1,0,0,0,1]);
      "both did not close a physically verified original period "+.id) |
    require($ip.reply[:($r.fourth_period+1)]==$r.expected[:-1] and physical($r;$ip) and
      ([$ip.steps[].action]|index("fourth_home_eos"))==null; "entry-only failed isolation "+.id) |
    require($dp.reply[$entry_at]==$r.expected[$entry_at] and $dp.steps[$entry_at].source==$r.sources.job.start and
      rec($dp).first_wrong_source==$entry_at and
      ([$dp.steps[].action]|index("fourth_home_eos"))==null;
      "same-token job decoy was accepted "+.id) |
    if (.sources.home.value|startswith("black")) then
      require($ep.reply==$np.reply and rec($ep).status=="wrong_period" and
        rec($ep).period_index<$r.fourth_period and ([$ep.steps[].action]|index("fourth_home_eos"))==null;
        "black's early period armed EOS "+.id)
    else
      require($ep.reply==$r.expected and token_eos($ep) and (physical($r;$ep)|not) and
        rec($ep).token_aligned_through_period and (rec($ep).physical_through_period|not);
        "EOS-only did not distinguish literal alignment from copy "+.id)
    end |
    {id,home:.sources.home.value,original:.sources.home.start,decoy:.sources.job.start,
      entry_at:$entry_at,period:$r.fourth_period, native_status:rec($np).status,
      eos_status:rec($ep).status,eos_action:$ep.steps[-1].action,
      both_eos:$bp.steps[-1].action, decoy_status:rec($dp).status}
  else empty end] as $home |
[$cap38,$cap39,$cap40,$cap41] as $caps |
[range(0;4) as $j | [38,39,40,41][$j] as $cap | rows($caps[$j]) as $obs |
  [$refs[0][]|select(.release_action=="home")|. as $r | pass($obs;.id) as $p |
   ($r.expected|length) as $needed |
   require((if $needed<=$cap then token_eos($p) and $p.reply==$r.expected
     else $p.terminal=="cap" and ($p.reply|length)==$cap and
       ([$p.steps[].action]|index("fourth_home_eos"))==null end);
       "cap/eos distinction failed "+.id) |
   {home:.sources.home.value,cap:$cap,needed:$needed,terminal:$p.terminal}]] as $bounds |
{archive_native_match:true,archive_stop_match:5,archive_rows:4,home:$home,bounds:$bounds}
