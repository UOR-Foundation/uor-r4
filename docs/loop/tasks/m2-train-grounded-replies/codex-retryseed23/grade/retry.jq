def need($ok;$msg): if $ok then . else error($msg) end;
def source($n): if $n==4294967295 then null else $n end;
def physical($t;$addr): if $addr==null then null else $t[$addr] end;
def before_offer($a;$i): $a.steps[:$i];
def scope($old;$a;$w;$arm):
  $old.home_entry as $g | $a.home_handoff.retry_seed as $offer |
  ($g!=null and $g.action=="non_next") as $reached |
  need($old.home_gate==$a.home_gate and $old.home_entry==$a.home_entry;
    "pre-intervention home gate differs at "+$w.id) |
  if $reached then
    $g.index as $i | $a.steps[$i] as $s | $old.steps[$i] as $n |
    need($old.home_gate.opener_matched==3 and $old.home_gate.job_period_index==$i-4 and
      $old.reply[$i-4:$i]==[16,617,2097,315] and $g.job_period_index==$i-4 and
      $g.requested_source==$w.home.value_start and $n.proposal_raw[16]!=3 and
      $n.proposal_raw[21:23]==[($g.inherited_source // 4294967295),$g.inherited_token] and
      before_offer($old;$i)==before_offer($a;$i) and
      $n.proposal_raw==$s.proposal_raw and $s.incoming_cursor==$n.incoming_cursor;
      "invalid non-Next opener or changed prefix at "+$w.id) |
    need(if $arm=="native" then $offer==null
      else $offer!=null and
        [$offer.index,$offer.mode,$offer.value_start,$offer.value_end,$offer.turn_end]==
        [$i,(if $arm=="verified" then "seed" else "rival" end),$w.home.value_start,$w.home.value_end,$w.current_user[1]] and
        [$offer.native_source,$offer.native_token]==[$g.inherited_source,$g.inherited_token] and
        $offer.proposed_token==physical($w.prompt;$offer.proposed_source) and
        (if $arm=="verified" then $offer.proposed_source==$w.home.value_start
         elif $offer.proposed_source!=null then $offer.proposed_source==$w.foil.value_start and
           $offer.proposed_source!=$w.home.value_start and $offer.proposed_token==$w.prompt[$w.home.value_start]
         else $offer.status=="rival_unavailable" end) and
        (if $offer.status=="latched" then $arm=="verified" and
           [$s.action,$s.source,$s.emitted]==["retry_home_seed",$w.home.value_start,$w.prompt[$w.home.value_start]] and
           ($a.steps[$i+1]==null or $a.steps[$i+1].incoming_cursor==$s.source)
         else $s==$n and ($offer.status|IN("wrong_address","rival_unavailable","source_unverified","native_proposal_not_realized")) end)
      end; "unbound retry offer at "+$w.id) |
    need($arm!="rival" or ($a|del(.home_handoff.retry_seed))==$old;"rejected rival changed native trajectory at "+$w.id) |
    {reached:true,index:$i,native_address:$n.source,native_token:$n.emitted,offer:$offer,returned_address:$s.source,
     returned_token:$s.emitted,home_address:$w.home.value_start,foil_address:$w.foil.value_start}
  else need($a==$old and $offer==null;"non-reached trajectory changed at "+$w.id) |
    {reached:false,gate:$g.action,phase:$old.home_gate.phase,matched:$old.home_gate.opener_matched}
  end;
($native[0]|INDEX(.id)) as $n | ($raw[0]|INDEX(.id)) as $r |
($scores[0]|INDEX(.id)) as $v |
[.[] as $w | $n[$w.id] as $old | $r[$w.id] as $a |
  need($a.home_locator==$old.home_locator and
    $a.baseline.empty_read_retry==$old.baseline.empty_read_retry and
    ($a.baseline.passes|length)==($old.baseline.passes|length) and
    $old.baseline.passes[0]==$a.baseline.passes[0] and
    $a.baseline.passes[0].home_handoff.retry_seed==null;
    "changed first pass, source read or retry decision at "+$w.id) |
  (if $old.baseline.empty_read_retry then scope($old.baseline.passes[1];$a.baseline.passes[1];$w;$arm)
   else need($a==$old;"nonretry row differs at "+$w.id) | {reached:false,gate:"no_retry"} end) as $gate |
  $v[$w.id]+{wording:$w.wording,question:$w.question,fact_values:$w.fact_values,retry_gate:$gate}]
