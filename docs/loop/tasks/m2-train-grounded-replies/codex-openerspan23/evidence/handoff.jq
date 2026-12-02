def piece: if .==null then null elif .==1 then "<EOS>" else $tokens[0][.]|implode end;
def step($p;$i): $p.steps[$i] | if .==null then null else {index,form,entry,source,incoming_cursor,lookup_cursor,emitted,piece:(.emitted|piece),action,
 stock_source,stock_token:(.stock_token|piece)} end;
def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def result($s;$p):
 {first:$s.passes[0].physical,returned:$s.passes[-1].physical,retry:$s.retry,terminal:$p[0].terminal,final_terminal:$p[-1].terminal,
 first_bad_text:($s.passes[0].wrong|if .==null then null else [.[0],(.[1]|piece),(.[2]|piece)] end),
 first_bad_token_or_copy:($s.passes[0].physical_wrong|if .==null then null else [.[0],(.[1]|piece),(.[2]|piece),.[3],.[4]] end)};
def summary: {rows:length,attempts:(length+n(.result.retry)),first_exact:n(.result.first),ret_exact:n(.result.returned),
 retries:n(.result.retry),discarded_exact:n(.result.retry and .result.first),false_accepts:n((.result.retry|not) and (.result.first|not)),
 gate:hist([.gate.phase,.gate.opener_matched,.entry.action,.handoff.status]),accept:hist(.endpoint.status),
 authenticated_three:n(.triplet),role_of_first_value:hist(.source_class),incoming_from_endpoint:n(.value_cursor_from_endpoint),
 entered_original:n(.source_class=="original home"),period_copied:n(.copied_home),job_home_text_prefix_exact:n(.complete_prefix),
 next_step:hist([.at_value.action,.at_value.form]),first_bad_text:hist(.result.first_bad_text),remaining_misses:hist(.unresolved)};
($base|INDEX(.id)) as $base|($native[0]|INDEX(.id)) as $n|($raw[0]|INDEX(.id)) as $raw|
($conditions[0]|INDEX(.id)) as $c|($refs[0]|INDEX(.id)) as $g|
map(. as $s|$raw[.id] as $w|$n[.id] as $b|$w.baseline.passes[0] as $p |
 $g[.id] as $ref|$c[.id] as $t|($ref.gold|index(16)) as $j|($j+4) as $value|
 $p.steps[$j+1].source as $you|$w.home_locator.candidate.value_start as $home|$w.home_locator.candidate.value_end as $period|
 $p.steps[$value].source as $src | ($ref.first_prompt|length) as $lo |($lo+($ref.first_reply|length)) as $hi|
 {id,fact:$t.fact_id,question:$t.question_id,terminal:$t.terminal_action,targeted:($b.baseline.passes[0].assistant_successor.status=="latched"),
 result:result($s;$w.baseline.passes),baseline:result($base[.id];$b.baseline.passes),
 gate:$p.home_gate,entry:$p.home_entry,handoff:$p.home_handoff.event,endpoint:$p.assistant_span,
 miss_count:($p.miss_events|length),unresolved:([$p.miss_events[]|select(.resolution=="unresolved")|[.index,.form]]|unique),
 job_period:$j,home:$home,home_period:$period,foil:$t.foil_entry_start,assistant_bounds:[$lo,$hi],
 opener:[$p.steps[$j+1:$value][]|[.index,.emitted,.source]],
 triplet:($you!=null and $you>=$lo and $you+2<$hi and $p.reply[$j+1:$value]==[617,2097,315] and
  [$p.steps[$j+1:$value][].source]==[$you,$you+1,$you+2] and $w.prompt[$you:$you+3]==[617,2097,315]),
 at_value:step($p;$value),following:step($p;$value+1),after_period:step($p;$value+$period-$home+1),
 value_cursor_from_endpoint:($p.steps[$value].incoming_cursor!=null and $you!=null and $p.steps[$value].incoming_cursor==$you+2),
 source_class:(if $src==null then "no address" elif $src==$home then "original home" elif $src==$t.foil_entry_start then "user rival" elif $src>=$lo and $src<$hi then "assistant history" else "other" end),
 copied_home:([$p.steps[$value:($value+$period-$home+1)][].source]==[range($home;$period+1)] and $p.reply[$value:($value+$period-$home+1)]==$w.prompt[$home:$period+1]),
 complete_prefix:($p.reply[:($value+$period-$home+1)]==$ref.gold[:($value+$period-$home+1)])}) |
{all:summary,targeted:(map(select(.targeted))|summary),untouched:(map(select(.targeted|not))|summary),
 by_wording:(group_by(.question)|map({wording:.[0].question,first:n(.result.first),returned:n(.result.returned),retried:n(.result.retry),rows:length})),
 witnesses:(map(select(.targeted))|group_by([.source_class,.result.first_bad_text[2],.result.retry])|map(.[0]))}
