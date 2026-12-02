def insist($ok;$msg): if $ok then . else error($msg) end;
def first_diff($a;$b):
  first(range(0;([($a|length),($b|length)]|max)) as $i|select($a[$i]!=$b[$i])|$i) // null;
def next_key($mode):
  [0,0,1432256,33558528,0,0,0,1] as $pass | [0,0,1432216,339111936,0,0,0,1] as $fail |
  if $mode=="swap" and .==$pass then $fail elif $mode=="swap" and .==$fail then $pass else . end;
def decision:
  if .==null then null else
    {index,token:.emitted,source,kind,form,entry,history:.raw[6:14],action,lookup_cursor,stock_token} end;
def checked_pass($g;$w;$origin;$base;$mode;$start):
  . as $p | $p.post_job as $b | ($g.job|length) as $j |
  (first_diff($p.reply;$g.gold)) as $wrong |
  (first_diff($p.reply;$base.reply)) as $delta |
  ($b!=null) as $reached |
  (if $reached then $b.index else null end) as $i |
  insist($p.reply==[$p.steps[].emitted] and ($p.reply|length)<=48 and
         ($p.terminal!="eos" or $p.reply[-1]==1) and all($p.reply[:-1][]; .!=1);"invalid emitted stream") |
  if $reached then
    insist($b.index==$j and $p.reply[:$i]==$g.job and $g.gold[$i]==617 and
      $b.period_index==$i-1 and $p.steps[$i-1].emitted==16 and $p.steps[$i-1].source!=null and
      $w.prompt[$p.steps[$i-1].source]==16;"emission does not locate original job period") |
    insist(all(range(3;$i); . as $k | $p.steps[$k].source==$start+$k-3 and
      $p.steps[$k].emitted==$w.prompt[$start+$k-3]);"job prefix lost original contiguous source") |
    insist($b.selector.history==($b.global_history|next_key($mode)) and
      $b.period_step==$p.steps[$i-1] and $b.emitted_step==($p.steps[$i]//null);"wrong effective key or step") |
    insist(($b.key_swap==null and $mode=="frozen") or
      ($b.key_swap.native_key==$b.global_history and $b.key_swap.effective_key==$b.selector.history and
       $b.key_swap.mode==$mode);"metadata disagrees with applied query") |
    if $base!=null then
      insist($base.post_job.global_history==$b.global_history and
        $base.steps[:$i]==$p.steps[:$i] and
        ([$base.post_job.selector,$b.selector]|map({forms,ahead,incoming_cursor,lookup_cursor,empty_read,reads,original_forms})|unique|length)==1;
        "pre-boundary trajectory or unrelated decision input changed") else . end
  else . end |
  ($p.steps[$j].source // null) as $src |
  {empty:$p.empty_read,discarded:$p.discarded,terminal:$p.terminal,exhaustion:$p.exhaustion,reply:$p.reply,
   exact:($p.reply==$g.gold and $p.terminal=="eos"),
   wrong:(if $wrong!=null then {offset:$wrong,from_job_end:($wrong-$j),expected:$g.gold[$wrong],
    actual:$p.reply[$wrong],read:($p.steps[$wrong]|decision)} else null end),
   native_first_difference:(if $base==null then null else $delta end),
   boundary:(if $reached then {index:$i,global:$b.global_history,effective:$b.selector.history,
      tail:$b.selector.ahead,empty:$b.selector.empty_read,period_source:$p.steps[$i-1].source,
      probes:($b.selector.rows|length),occupied:([$b.selector.rows[]|select(.present)]|length),
      form:$b.selector.winner.form,entry:$b.selector.winner.entry,actual:$p.reply[$i],key_status:$b.key_swap.status,
      proposal_source:$b.proposal_source,source:$src,assistant_address:$origin.opener_address,
      assistant_next_token:(if $origin.opener_address!=null then $w.prompt[$origin.opener_address+1] else null end),
      exact_source:($origin.opener_address!=null and $src==$origin.opener_address and
        $p.reply[$i]==617 and $w.prompt[$src]==617),
      next_steps:[$p.steps[$i:$i+4][]|decision]} else null end)};
($gold[0]|INDEX(.id)) as $refs | ($addresses[0]|INDEX(.id)) as $orig |
($frozen[0]|INDEX(.id)) as $old | ($input[0].rows|INDEX(.id)) as $starts |
insist(length==128 and (map(.id)|unique|length)==128 and ($refs|length)==128 and ($orig|length)==128;"incomplete inputs") |
map(. as $w | $refs[.id] as $g | $orig[.id] as $o | $old[.id] as $b |
  select($g.intent==$intent) | $w.baseline as $v |
  insist($g.id==$o.id and $w.prompt==$b.prompt and $w.prompt[$o.first_address]==$o.first_id and
    $g.gold[-1]==1 and $v.reply==$v.passes[-1].reply and ($v.passes[-1].discarded|not) and
    $v.empty_read_retry==(($v.passes|length)==2);"identity or disposition") |
  {id:$g.id,pair:$g.pair,wording:$g.wording,intent:$g.intent,gold:$g.gold,
   first_assistant:$o,retry:$v.empty_read_retry,
   passes:[$v.passes[] | . as $p |
     ([$b.baseline.passes[]|select(.empty_read==$p.empty_read)][0]) as $base |
     checked_pass($g;$w;$o;$base;$mode;$starts[$g.id].job_entry_start)]})
