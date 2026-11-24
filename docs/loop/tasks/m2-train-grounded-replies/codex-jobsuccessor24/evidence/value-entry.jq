def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def text_of($dict;$t): if $t==null then null else $dict[$t|tostring]|gsub("Ġ";" ")|gsub("Ċ";"\n") end;
def value_trace($r;$p;$dict):
  ($r.home_period+1) as $i | ($i+3) as $v | ($r.sources.job) as $j |
  ($j.period - $j.start + 1) as $width |
  [$p.steps[$i:$v][]|.raw[22]] as $prefix |
  [$p.steps[$v:$v+$width][]|.raw[22]] as $value |
  [range($v;$v+$width) as $k | $p.steps[$k].raw[21] |
    if .==4294967295 then null else . end] as $addresses |
  ($p.steps[$v+$width]//null) as $after |
  ($p.job_successor_receipt.connector_lookup//{}) as $reader |
  {prefix:$prefix,at_value:($prefix==[2997,1541,435]),observed_tokens:$value,observed_sources:$addresses,
   entry_word:text_of($dict;($value[0]//null)),entry_source:$addresses[0],
   entry_action:$p.steps[$v].action,entry_kind:$p.steps[$v].raw[0],
   expected_entry:$j.start,expected_entry_word:text_of($dict;$r.prompt[$j.start]),
   literal_to_period:($value==$r.prompt[$j.start:$j.period+1]),
   physical_to_period:($addresses==[range($j.start;$j.period+1)] and $value==$r.prompt[$j.start:$j.period+1]),
   original_at_first:($addresses[0]==$j.start and $value[0]==$r.prompt[$j.start]),
   any_original_address:any($addresses[];.!=null and .>=$j.start and .<=$j.period),
   all_sources_empty:all($addresses[];.==null),
   next_index:($v+$width),after_period:text_of($dict;($after.raw[22]//null)),
   connector_source:$p.steps[$i+2].source,connector_word:text_of($dict;($p.steps[$i+2].emitted//null)),
   connector_winner:($reader.held_winner// $reader.ladder_winner // null),
   terminal:$p.terminal};
def summary:
 {total:length,reached_value:map(select(.at_value))|length,
  after_native_is:(map(select(.at_value))|{
   count:length,literal_first:map(select(.entry_word==.expected_entry_word))|length,
   original_entry:map(select(.original_at_first))|length,literal_to_period:map(select(.literal_to_period))|length,
   source_to_period:map(select(.physical_to_period))|length,any_original_address:map(select(.any_original_address))|length,
   all_sources_empty:map(select(.all_sources_empty))|length,entry_actions:hist([.entry_action,.entry_kind,.entry_source==null]),
   connector_winners:hist([.connector_word,.connector_source,.connector_winner.ladder_winner,.connector_winner.entry]),
   after_literally_matching_period:map(select(.literal_to_period))|hist([.after_period,.terminal])})};
($tok[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $vocab |
($vocab+($tok[0].added_tokens|map({key:(.id|tostring),value:.content})|from_entries)) as $dict |
($ref[0].rows|INDEX(.id)) as $r |
[.rows[]|select($r[.id].pending=="job")|. as $reply|$r[.id] as $case|
 {id,pair:$case.pair,first:value_trace($case;.passes[0];$dict),returned:value_trace($case;.passes[-1];$dict)}] |
 {first:map(.first)|summary,returned:map(.returned)|summary,
  examples:(group_by([.first.literal_to_period,.first.original_at_first,.first.after_period,.first.terminal])|map(sort_by(.id)|.[0]))}
