def votes($keys;$r;$f;$prompt):
 [$keys[] as $key|[range($f.scan_start;$f.scan_end-1) as $i|select([1,16777216+4096*$prompt[$i]+$prompt[$i+1]]==$key)|$i] as $addrs|
   if ($addrs|length)==0 or $addrs!=[$f.matched_tape_keys[]|select(.address==$key)|.offset] then error("stored feature lacks a physical source") else
   {key:$key,starts:$addrs,within:([$addrs[]|select(. >= $r[0] and .+2 <= $r[1])]|length),
    touches:([$addrs[]|select(. < $r[1] and .+2 > $r[0])]|length),
    background:([$addrs[]|select(.+2 <= $r[0] or . >= $r[1])]|length)} end];
def histogram:group_by(.)|map({value:.[0],count:length});
([$diff[0][]|.stop,.continue]|INDEX(.id)) as $spans|($gold[0]|INDEX(.id)) as $labels|
map(. as $row|($spans[.id]//error("no wording span")) as $s|$labels[.id] as $g|.baseline.passes[0] as $pass|
 ($pass.instruction_carry//$pass.third_period.instruction_carry//error("no carry receipt")) as $c|$c.feature as $f|
 if $row.prompt[$f.scan_start:$f.scan_end]!=$f.token_ids or $row.prompt[$s.prompt_token_range[0]:$s.prompt_token_range[1]]!=$s.token_ids then
 error("address/stored token discrepancy") else . end|
 {id,pair:$g.pair,wording:$g.wording,intent:$g.intent,ending:$g.ending,edit:$s.text,edit_tokens:($s.token_ids|length),
  stop_score:$f.stop_score,home_score:$f.home_score,state:$c.written_state,consumed:$c.consume.state,reason:$f.reason,
  stop:votes($f.stop_matches;$s.prompt_token_range;$f;$row.prompt),home:votes($f.home_matches;$s.prompt_token_range;$f;$row.prompt),
  row:($pass.third_period.state_lookup.winner|{form,token}),expected:(if $g.intent=="stop" then 1 else 617 end)
 })
