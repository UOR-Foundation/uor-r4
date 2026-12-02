def error_at($want;$got):
  first(range(0; [($want|length),($got|length)]|max) as $i|select($got[$i]!=$want[$i])|{at:$i,want:$want[$i],got:$got[$i]}) // null;
($records[0].rows|INDEX(.id)) as $actual |
[.rows[]|select(.release_action==$direction)|. as $r
 | $actual[.id] as $record | ($record.passes[-1]) as $last |
 ($last.steps|map(.emitted)) as $ids | ($last.steps|map(.source)) as $src |
 if $ids!=$record.reply or $ids!=$last.reply then error("trace/reply disagree") else . end |
 [$r.expected_full_sources|to_entries[]|select(.value!=null)|.key] as $copied |
 ($r.fourth_period) as $end | ($r.third_period+4) as $start |
 {id:$r.id,pair:$r.pair,direction:$direction,arm:$arm,
  exact:($ids==$r.expected_full and $last.terminal=="eos"),
  address_exact:($ids==$r.expected_full and $last.terminal=="eos" and all($copied[]; . as $i|$r.expected_full_sources[$i]==$src[$i])),
  first:error_at($r.expected_full;$ids),first_pass:error_at($r.expected_full;$record.passes[0].reply),
  retries:(($record.passes|length)-1),steps:([$record.passes[].steps|length]|add),
  source:(if $end==null then null else {first:$src[$start],second:$src[$start+1],period:$src[$end],
    want_first:$r.sources.home.start,want_period:$r.sources.home.period,
    fourth_literal:($ids[$start:$end+1]==$r.expected_full[$start:$end+1]),
    physical:($src[$start:$end+1]==$r.expected_full_sources[$start:$end+1])} end)}]
