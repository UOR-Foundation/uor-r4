def num(f):map(select(f))|length;
def groups(f):group_by(f)|map({value:(.[0]|f),n:length});
def piece:if .==null then null elif .==1 then "<EOS>" else $pieces[0][.]|implode end;
def wrong:if .==null then null else [.[0],(.[1]|piece),(.[2]|piece)] end;
def source_error($a;$b):
  first(range(0;([($a.steps|length),($b.steps|length)]|min)) as $i|
    select($a.steps[$i].source!=$b.steps[$i].source)|$i)//null;
def summary: {rows:length,first:num(.first),returned:num(.ret),retries:num(.retry),fallbacks_exact:num(.retry and .ret),
 first_steps:(map(.steps[0])|add//0),retry_steps:(map(.steps[1])|add//0),total_steps:(map(.steps|add)|add//0),
 first_eos:num(.first_terminal=="eos"),returned_eos:num(.last_terminal=="eos"),first_states:groups(.first_terminal),return_states:groups(.last_terminal),
 reasons:groups(.reason),first_wrong:groups(.wrong),returned_wrong:groups(.last_wrong),
 first_wrong_emission:num(.wrong!=null and .wrong[2]!=null),first_missing_token:num(.wrong!=null and .wrong[2]==null),
 suppressed_inexact:num((.retry|not) and (.first|not)),exact_discard:num(.retry and .first)};
($raw[0]|INDEX(.id)) as $raw|($baseline[0]|INDEX(.id)) as $prior|($clean[0]|INDEX(.id)) as $clean|($oracle[0]|INDEX(.id)) as $oracle|
($reference[0]|INDEX(.id)) as $ref|($conditions[0]|INDEX(.id)) as $conditions|
($arm|startswith("cap-")) as $cap|($arm|startswith("wrong-")) as $fault|($arm|endswith("-extra")) as $extra|
map(. as $s | .id as $id | $raw[$id] as $w|$w.baseline as $b|$b.passes[0] as $p|$b.passes[-1] as $z|
 $prior[$id].baseline.passes[0] as $base|$clean[$id].baseline.passes[0] as $clean|
 $ref[$id].gold as $gold|$conditions[$id] as $cond|$p.suffix_read as $hit| ($p.reply|length) as $len|
 (if $cap then 21 else 48 end) as $limit|
 (if $p.reply[-1]==1 then "eos" elif ($p.exhaustion.index!=null and $p.exhaustion.index==$len) then "exhausted"
  elif $len==$limit then "cap" else "unclassified" end) as $end|
 ([$p.miss_events[]|select(.resolution=="unresolved")]|length) as $unresolved|
 (if $unresolved>0 and $extra and $end=="exhausted" then "both" elif $unresolved>0 then "unresolved"
  elif $extra and $end=="exhausted" then "exhaustion" else "none" end) as $reason|
 ($s.retry and ($cap|not) and ($oracle[$id].baseline.passes|length)==2) as $shared|
 ([$gold|to_entries[]|select(.value==16)|.key][1]+1) as $suffix|
 {id:$id,first:.passes[0].physical,ret:.passes[-1].physical,retry,wrong:(.passes[0].wrong|wrong),
 last_wrong:(.passes[-1].wrong|wrong),first_terminal:$p.terminal,last_terminal:$z.terminal,
 steps:[$len,([$b.passes[1:][]|.steps|length]|add//0)],end:$end,reason:$reason,ledger:$unresolved,
 hit:($hit!=null),reached:($clean.period_evidence.status=="accepted"),boundary:$suffix,expected:($gold[$suffix]|piece),
 gold_length:($gold|length),source:$hit.offered_source,period:$hit.period_source,exit_cursor:$p.exhaustion.lookup_cursor,
 source_diff:source_error($p;$clean),injected_word:($hit.offered_token|piece),cap_prefix_ok:(($cap|not) or ($p.steps==$clean.steps[:$limit])),
 same_first:($p.steps==$base.steps and $p.reply==$base.reply and $p.terminal==$base.terminal and $p.exhaustion==$base.exhaustion and
  $p.period_evidence==$base.period_evidence and $p.suffix_read==$base.suffix_read and $p.miss_events==$base.miss_events),
 cap_fallback_equal:(if $cap then $b.passes[1]==$prior[$id].baseline.passes[1] else true end),
  no_fault_on_fallback:all($b.passes[1:][];.suffix_read==null),oracle_equal:(if $shared then $b.passes[1]==$oracle[$id].baseline.passes[1] else null end),
 selection_ok:(.retry==($reason!="none") and $b.empty_read_retry==.retry and (($b.passes|length)==(if .retry then 2 else 1 end)) and $z.reply==$b.reply and
  $end==$p.terminal and $end!="unclassified" and ([$p.steps[].emitted]==$p.reply)) ,
 pair:$cond.terminal_pair,requested_stop:$cond.terminal_action,owed:$ref[$id].owed})|
if any(.[]; (.selection_ok|not) or (.same_first|not) or (.cap_prefix_ok|not) or (.no_fault_on_fallback|not) or .oracle_equal==false or (.cap_fallback_equal|not))
 then error("termination, first generation, cap prefix, fallback or selected return disagrees") else . end|
{overall:summary,reached:(map(select(.reached))|summary),unreached:(map(select(.reached|not))|summary),by_terminal:(group_by(.end)|map({end:.[0].end,counts:summary})),
 by_successor:(map(select(.reached))|group_by(.expected)|map({successor:.[0].expected,counts:summary})),
 both_pair_exact:(group_by(.pair)|{pairs:length,first:num(length==2 and all(.[];.first)),returned:num(length==2 and all(.[];.ret))}),
 fault_trace:(map(select(.hit))|{rows:length,positions:groups(.source_diff),source:groups(.source),exit_cursor:groups(.exit_cursor),tokens:groups([.expected,.injected_word])}),
 cap_edge:{finished_before_21:num(.end=="eos" and .steps[0]<21),eos_exactly_at_21:num(.end=="eos" and .steps[0]==21),genuine_cap_at_21:num(.end=="cap" and .steps[0]==21)},
 oracle_matched:num(.oracle_equal==true),examples:(group_by([.end,.hit,.expected])|map(.[0]))}
