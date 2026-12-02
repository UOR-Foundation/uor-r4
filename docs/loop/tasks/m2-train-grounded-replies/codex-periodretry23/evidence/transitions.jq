def count_if(f): map(select(f)) | length;
def hist(f): group_by(f) | map({value:(.[0]|f), rows:length});
def piece: if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def wrong: if .==null then null else {offset:.[0],expected:(.[1]|piece),actual:(.[2]|piece)} end;
def span_steps($p;$start;$end;$offset;$tape):
  all(range($start;$end+1); . as $a|$p.steps[$offset+$a-$start] as $s|
    $s.source==$a and $s.emitted==$tape[$a] and
    ($a==$start or ($s.incoming_cursor==$a-1 and $s.lookup_cursor==$a-1)));
def summary:
  {rows:length,first_exact:count_if(.first),returned_exact:count_if(.ret),retries:count_if(.retry),
   first_steps:(map(.steps[0])|add//0),retry_steps:(map(.steps[1])|add//0),total_steps:(map(.steps|add)|add//0),
   discarded_exact:count_if(.first and .retry),retained_inexact:count_if((.first|not) and (.retry|not)),
   first_wrong:hist(.first_wrong),returned_wrong:hist(.returned_wrong),first_emitted_eos:count_if(.first_eos),returned_emitted_eos:count_if(.last_eos)};
($raw[0]|INDEX(.id)) as $r | ($base[0]|INDEX(.id)) as $b | ($conditions[0]|INDEX(.id)) as $c |
map(. as $s | $r[.id] as $w | $b[.id] as $n | $c[.id] as $f |
  $w.baseline.passes[0] as $p | $n.baseline.passes[0] as $prior |
  $p.assistant_span as $ep | $w.home_locator.candidate as $home |
  $p.home_entry as $entry | ($p.job_evidence.resolved_ordinals//[]) as $cleared |
  ($prior.miss_events|to_entries|map(select(.value.resolution=="unresolved")|.key)) as $initial |
  ($p.miss_events|to_entries|map(select(.value.resolution=="unresolved")|.key)) as $remaining |
  {id,first:.passes[0].physical,ret:.passes[-1].physical,retry,steps:[($p.steps|length),([$w.baseline.passes[1:][]|.steps|length]|add//0)],
   first_wrong:(.passes[0].wrong|wrong),returned_wrong:(.passes[-1].wrong|wrong),
   first_eos:($p.terminal=="eos" and $p.reply[-1]==1),last_eos:($w.baseline.passes[-1]|.terminal=="eos" and .reply[-1]==1),
   first_untouched:($p.steps==$prior.steps and $p.reply==$prior.reply and $p.terminal==$prior.terminal and $w.home_locator==$n.home_locator),
   fallback_same:(if .retry then $w.baseline.passes[1]==$n.baseline.passes[1] else null end),
   correct_select:(.retry==($remaining|length>0) and $w.baseline.passes[-1].reply==$w.baseline.reply),
   same_misses:(($p.miss_events|map(del(.resolution)))==($prior.miss_events|map(del(.resolution)))),
   targeted:($prior.assistant_span!=null),ep:$ep.status,ep_index:$ep.index,ep_address:$ep.offered_source,
   first_home:(if $ep.status=="latched" then $p.steps[$ep.index+1].source else null end),
   end:$home.value_end,period_index:(if $ep.status=="latched" then $ep.index+1+$home.value_end-$home.value_start else null end),
   verified_copy:($ep.status=="latched" and $ep.released and $ep.span_verified and $w.home_locator.source_verified and
      $entry.actual_source==$home.value_start and $entry.index==$ep.index+1 and $entry.incoming_cursor==$ep.endpoint_source and
      $w.prompt[$home.value_end]==16 and span_steps($p;$home.value_start;$home.value_end;$entry.index;$w.prompt)),
   events:[$initial,$cleared,$remaining],event_diff:($initial-$remaining),eligible_events:all($cleared[]; . as $i|
      $prior.miss_events[$i]|.index==2 and ([1223,33,9]|index($prior.miss_events[$i].form))!=null),
   job_receipt:$p.job_evidence.status,gate:$p.period_evidence.status,condition:$f.terminal_action,question:$f.question_id,
   pair:$f.terminal_pair,gate_receipt:$p.period_evidence})|
if any(.[]; (.first_untouched|not) or .fallback_same==false or (.correct_select|not) or (.same_misses|not) or (.eligible_events|not) or .events[1]!=.event_diff)
then error("generation, selection, fallback, immutable misses, or resolved ordinals diverged") else . end |
{overall:summary,targeted:(map(select(.targeted))|summary),untouched:(map(select(.targeted|not))|summary),
 both_pair_exact:(group_by(.pair)|{pairs:length,first:count_if(length==2 and all(.[];.first)),returned:count_if(length==2 and all(.[];.ret))}),
 targets:(map(select(.targeted))|{rows:length,opener:hist(.ep),copy_through_period:count_if(.verified_copy),
 events:hist(.events),job_evidence:hist(.job_receipt),period_evidence:hist(.gate),question:hist(.question),
 addresses:hist([.ep_address,.first_home,.end,.period_index])}),
 witnesses:(map(select(.targeted))|group_by([.gate,.first_wrong,.ret])|map(.[0]))}
