# Local dated Wick controls reuse the frozen old ordinary tape.
include "guard";
include "physical";
$blind[0].rows[0] as $b | $spans[0].rows[0] as $s |
[$b.prompt[$s.job[0]:$s.job[1]+1],$b.prompt[$s.home[0]:$s.home[1]+1]] as [$j,$h] |
({id:$b.id,prompt:$b.prompt,pending:"stop",first_period:(2+($j|length)),
  home_period:(5+($j|length)+($h|length)),third_period:null,
  sources:{job:{start:$s.job[0],period:$s.job[1]},home:{start:$s.home[0],period:$s.home[1]}},
  expected:([2997,1541,435]+$j+[617,2097,315]+$h+[1]),
  copy:([null,null,null]+[range($s.job[0];$s.job[1]+1)]+[null,null,null]+[range($s.home[0];$s.home[1]+1)]+[null])}) as $w |
([$previous,$native,$stop,$job,$cap18,$cap19,$crossed] | map(.[0].rows[0])) as [$p,$n,$s,$j,$before,$on,$cross] |
$donor[0].stop.suffix as $suffix |
need(($n|untouched)==$p and ($j|untouched)==$p;"old selected-HOME parity and supplied-job pass-through") |
reduce [$p,$n,$s,$j,$before,$on,$cross][] as $raw (.; check_row($w;$raw)) |
reduce $n.passes[] as $attempt (.;verify_gate($w;$attempt;null;$suffix)) |
compare_arm($w;$n;$s;"stop";$suffix) |
compare_arm($w;$n;$j;"job";$suffix) |
need(($n.passes|length)==2 and $n.passes[0].post_home_receipt==null and $n.passes[1].post_home_receipt.status=="native" and
     ($n.passes[1]|score($w;.)|.home_through_period and (.exact|not)) and
     ($s.passes[1]|score($w;.)|.eos_at_true_release and .exact);
     "old authentic stop did not improve at verified second period") |
need($before.passes[-1].post_home_receipt==null and ($before.passes[-1]|score($w;.)|.home_through_period and .eos_missing) and
     ($on.passes[-1]|score($w;.)|.eos_at_true_release and .exact);
     "period at the budget cannot consult a lookup; one more step must resolve native EOS") |
need(all($cross.passes[];.post_home_receipt==null);"crossed old source intervals admitted a receipt") |
{row:$w.id,job_span:$w.sources.job,home_span:$w.sources.home,home_release:($w.home_period+1),
 matched_native_predecessor:true,matched_pending_job:true, native_returned:score($w;$n.passes[-1]),
 stop_returned:score($w;$s.passes[-1]),first_attempt_stops:[$n.passes[0].terminal,$s.passes[0].terminal,$j.passes[0].terminal],
 cap_without_lookup:$before.passes[-1].terminal,cap_with_lookup:$on.passes[-1].terminal,cross_trigger:false}
