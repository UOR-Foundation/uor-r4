def ensure($ok;$why): if $ok then . else error($why) end;
def normalized: del(.slot,.rank);
def checked($n;$r;$prompt):
 $n.form_order.event as $a | $r.form_order.event as $b |
 ensure(($a==null)==($b==null);"unpaired target") |
 if $a==null then
   ensure(($n|del(.form_order))==($r|del(.form_order));"non-trigger trajectory changed") |
   {target:false}
 else
   ensure($a.decision==$b.decision and $a.decision.index==$n.home_span.release_index+1 and
     $n.home_span==$r.home_span and $n.home_release_lookup==$r.home_release_lookup and
     $n.assistant_next==$r.assistant_next and $n.home_handoff==$r.home_handoff and
     $n.steps[:$a.decision.index]==$r.steps[:$b.decision.index] and ($a.touched|not) and
     ($a.rows|length)==($b.rows|length);"scope or prefix changed") |
   [$b.rows[] | select(.swapped)] as $swaps |
   ensure(($swaps|length)==(if $b.touched then 1 else 0 end);"incorrect edit count") |
   [range(0;$a.rows|length) as $i | $a.rows[$i] as $x | $b.rows[$i] as $y |
    ensure($x.prior==$x.effective and $x.prior==$y.prior and
      ($y.prior|map(normalized)|sort_by(.original_slot))==($y.effective|map(normalized)|sort_by(.original_slot));"row or counts changed") |
    if $y.swapped then
      $y.pair as $s |
      ensure($s!=null and ($s[0]!=$s[1]) and
        all($y.effective[]; .slot==(if .original_slot==$s[0] then $s[1] elif .original_slot==$s[1] then $s[0] else .original_slot end));"not a physical swap")
    else ensure($y.prior==$y.effective;"unpermitted row edit") end | true] as $verified |
   ensure(all([$a,$b][]; .winner==null or
     ((.rows[.winner.row].effective|INDEX(.slot))[.winner.slot|tostring].entry==.winner.entry));"winner lookup mismatch") |
   {target:true,swaps:($swaps|length),native:$a.winner,reversed:$b.winner,
    same_next:($n.steps[$a.decision.index].emitted==$r.steps[$b.decision.index].emitted),
    same_ids:($n.reply==$r.reply),same_terminal:($n.terminal==$r.terminal),
    physical_source_verified:($b.winner.source==null or $prompt[$b.winner.source]==$b.emitted_token)}
 end;
($base[0]|INDEX(.id)) as $by |
map(. as $row | .baseline as $r | $by[.id] as $native | $native.baseline as $n |
 ensure($native.prompt==$row.prompt and $native!=null;"unmatched strict prompt") |
 {id,compared:[range(0;$r.passes|length) as $k|$r.passes[$k] as $rp |
  ([$n.passes[]|select(.empty_read==$rp.empty_read)]|first) as $np |
  if $np!=null then checked($np;$rp;$row.prompt) else {unmatched_pass:true} end],
  native_retry:$n.empty_read_retry,reversed_retry:$r.empty_read_retry})
