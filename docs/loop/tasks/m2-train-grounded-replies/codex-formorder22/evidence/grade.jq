def need($yes;$msg): if $yes then . else error($msg) end;
def difference($a;$b):
  first(range(0; ([($a|length),($b|length)]|max)) | select($a[.]!=$b[.])) // null;
def atstep: if .==null then null else
  {index,form,entry,emitted,source,action,stock_token,stock_source,fallback} end;
def pass($gold;$h;$prompt):
 . as $p | ($gold.job|length) as $j | $gold.home[3:] as $value |
 ($p.job_carry.decisions[0].lookup) as $lookup |
 ($lookup.rows // [] | map(select(.form==1223 and .stage=="answer" and .present)) | first) as $row |
 (if $lookup.index==null then null else $p.steps[$lookup.index] end) as $choice |
 difference($p.reply;$gold.gold) as $miss |
 need($p.reply==[$p.steps[].emitted] and ($p.terminal!="eos" or $p.reply[-1]==1);"invalid realized reply") |
 {reply,terminal,empty_read,discarded,exact:($p.reply==$gold.gold and $p.terminal=="eos"),
  first_wrong:(if $miss==null then null else {index:$miss,gold:$gold.gold[$miss],emitted:$p.reply[$miss],read:($p.steps[$miss]|atstep)} end),
  handoff:$p.home_handoff.event.status,opener_source:$p.steps[$j].source,assistant_next:$p.steps[$j+1].source,
  home_source:$h.home_entry_start,period_source:$p.home_span.period_source,period_index:$p.home_span.period_index,
  release_index:$p.home_span.release_index,release_emitted:(if $p.home_span.release_index!=null then $p.reply[$p.home_span.release_index] else null end),
  physical_home:($p.reply[$j+3:$j+3+($value|length)]==$value and
    [$p.steps[$j+3:$j+3+($value|length)][]|.source]==[range($h.home_entry_start;$h.home_value_end+1)]),
  release_verified:($p.home_span.stop=="complete" and $p.home_span.period_source==$h.home_value_end and
    $p.home_span.period_index==$j+($gold.home|length)-1 and $p.home_span.release_index==$j+($gold.home|length) and
    $p.home_release_lookup.index==$p.home_span.release_index and $p.home_release_lookup.incoming_cursor==$h.home_value_end),
  order:($p.form_order.event | if .==null then null else {index:.decision.index,touched,winner,emitted_token,emitted_source,rows:[.rows[]|{pair,swapped,prior:[.prior[]|select(.original_slot==0 or .original_slot==1)],effective:[.effective[]|select(.original_slot==0 or .original_slot==1)]}]} end),
  scope:(if $lookup.index!=null then {index:$lookup.index,history:$lookup.history,form:$lookup.winner.form,
    entries:$row.entries,winner:$lookup.winner.entry,source:$lookup.winner.source,
    read:($choice|atstep),addressed_id:(if $choice.source!=null then $prompt[$choice.source] else null end)}
    else null end)};
($gold[0]|INDEX(.id)) as $refs | ($homes[0]|INDEX(.id)) as $spans | ($input[0].rows|INDEX(.id)) as $inputs |
need(length==($refs|length) and length==($spans|length) and length==($inputs|length) and (map(.id)|unique|length)==length;"incomplete capture or outputs") |
map(. as $r | $refs[$r.id] as $g | $spans[$r.id] as $h | $inputs[$r.id] as $s |
 need($g!=null and $r.prompt==$s.prompt and $s.home_entry_start==$h.home_entry_start and
    $r.prompt[$h.home_entry_start:$h.home_value_end+1]==$g.home[3:] and
    $g.gold==($g.job+$g.home+$g.job+(if $g.intent=="continue" then $g.home else [] end)+[1]);"reference/source mismatch") |
 select($g.intent==$intent) |
 need($r.baseline.reply==$r.baseline.passes[-1].reply and ($r.baseline.passes[-1].discarded|not);"retained pass mismatch") |
 {id,pair:$g.pair,intent:$g.intent,wording:$g.wording,ending:$g.ending,gold:$g.gold,
 retry:$r.baseline.empty_read_retry,passes:[$r.baseline.passes[] | pass($g;$h;$r.prompt)]})
