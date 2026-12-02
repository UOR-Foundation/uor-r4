def ensure($x;$why): if $x then . else error($why) end;
def fp: .baseline.passes[0];
def strip_policy: del(.baseline.passes[].mismatch_retry);
def strip_new: del(.baseline.passes[].mismatch_retry,.baseline.passes[].terminal_check);
def firstgen: fp|del(.discarded,.mismatch_retry);
def test_attempt($enabled;$k):
 . as $p|.mismatch_retry as $m|(.terminal_check.status//"unavailable") as $status |
 ($status=="mismatch" and .terminal_check.complete and .terminal=="eos") as $mismatch |
 (.direct_retry_evidence.retry_event_ordinals|length>0) as $unresolved | (.terminal=="exhausted" and .exhaustion!=null) as $ex |
 ([(if $unresolved then "unresolved" else empty end),(if $ex then "exhaustion" else empty end),
   (if $enabled and $mismatch then "mismatch" else empty end)]) as $cs |
 $m.attempt==$k+1 and $m.enabled==$enabled and $m.check_status==$status and $m.verified_mismatch==$mismatch and
 $m.budget_available==($k==0) and $m.unresolved_miss==$unresolved and $m.exhausted_before_eos==$ex and
 $m.causes==$cs and $m.retry==($k==0 and ($cs|length)>0) and .discarded==$m.retry;
def decisions($enabled):
 .baseline as $b | ($b.passes|length) as $n | ($n>=1 and $n<=2) and
 all(range(0;$n); . as $k| $b.passes[$k]|test_attempt($enabled;$k)) and
 $b.empty_read_retry==($n==2) and $b.reply==$b.passes[-1].reply and $b.steps==$b.passes[-1].steps;
($gold[0]|INDEX(.id)) as $gs | ($design[0]|INDEX(.id)) as $d | . as $all |
ensure(all(.[];length==8);"size") |
[range(0;8) as $i | [$all[]|.[$i]] as [$co,$to,$po,$cn,$tn,$pn,$cap,$capold,$ex,$oracle] |
 $co.id as $id | $gs[$id] as $gold | $d[$id] as $row |
 ($design[0][]|select(.pair==$row.pair and .id!=$id)|.id) as $pair | $gs[$pair].gold as $alt |
 ensure(all($all[];.[$i].id==$id);"id") |
 ensure(($cn|strip_policy)==$co and ($po|strip_policy)==$to and ($tn|firstgen)==($to|firstgen)
   and ($pn|firstgen)==($tn|firstgen);"clean controls or first generation") |
 ensure(($po|decisions(false)) and all([$cn,$tn,$pn,$cap,$ex][];decisions(true));"attempt accounting") |
 ensure(($cap|strip_new)==$capold and ($ex|strip_new)==$oracle;"unknown and exhausted path changed") |
 ensure(all([$to,$po,$tn,$pn][];fp.reply==$alt and fp.terminal_check.status=="mismatch")
   and $tn.baseline.empty_read_retry and $pn.baseline.empty_read_retry and $tn.baseline.passes[1].terminal_swap==null;
   "mismatch retry threshold or transient re-swap") |
 ($tn.baseline.passes[1]) as $t2 | ($pn.baseline.passes[1]) as $p2 |
 (if ($oracle.baseline.passes|length)==2 then
    ensure(($t2|del(.mismatch_retry,.terminal_check))==$oracle.baseline.passes[1];"fallback oracle")
  else . end) |
 ensure($t2.terminal_check.status=="match" and $t2.reply==$gold.gold and
   $p2.terminal_check.status=="mismatch" and $p2.terminal_swap.original==$row.stop and $p2.reply==$alt and
   $p2.terminal=="eos" and ($p2.mismatch_retry.budget_available|not) and ($p2.mismatch_retry.retry|not);"second-pass fault persistence") |
 {id:$id,site:$to.baseline.passes[0].terminal_swap.site,original:$row.stop,shared_oracle:($oracle.baseline.passes|length==2),
  transient_return:$t2.terminal_check.status,persistent_return:$p2.terminal_check.status,
  cap:($cap|fp.mismatch_retry),exhaust:($ex|fp.mismatch_retry),final_causes:$p2.mismatch_retry.causes}
] | ensure(any(.[];.shared_oracle) and any(.[];.exhaust.exhausted_before_eos) and
           any(.[];.cap.check_status=="unverified" or .cap.check_status=="unavailable");"finite controls")
