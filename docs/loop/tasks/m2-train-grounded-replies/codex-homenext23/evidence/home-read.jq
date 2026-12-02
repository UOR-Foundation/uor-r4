def piece: if .==null then null elif .==1 then "<EOS>" else $words[0][.]|implode end;
def take($p;$i): $p.steps[$i]|if .==null then null else {index,form,source,incoming_cursor,emitted,piece:(.emitted|piece),action} end;
def n(f):map(select(f))|length;
($refs[0]|INDEX(.id)) as $g|($conditions[0]|INDEX(.id)) as $c|
map(select(.baseline.passes[0].job_open.status=="latched") | . as $row | .baseline.passes[0] as $p |
 $g[.id] as $ref|(.home_locator.candidate.value_start) as $home|(.home_locator.candidate.value_end) as $period|
 ($ref.gold|index(16)) as $j| ($ref.first_prompt|length) as $assistant|
 ($p.steps[$j+1].source) as $you|($j+4) as $entry|($entry+$period-$home) as $release|
 {id,job_period:$j,home,period,foil:$c[.id].foil_entry_start,first_home_opener:
  ($p.reply[$j+1:$entry]==[617,2097,315]),first_you:$you,
  first_you_auth:($you!=null and $you >= $assistant and ($you+2)<($assistant+($ref.first_reply|length)) and $row.prompt[$you:$you+3]==[617,2097,315]),
  next_live:($p.steps[$j+2].emitted==2097 and $you!=null and $p.steps[$j+2].source==$you+1),
  next_in:($p.steps[$j+3].emitted==315 and $you!=null and $p.steps[$j+3].source==$you+2),
  entry_at_home:($p.steps[$entry].source==$home),entry_at_foil:($p.steps[$entry].source==$c[.id].foil_entry_start),
  entire_home_original:(([$p.steps[$entry:$release+1][].source]==[range($home;$period+1)]) and $p.reply[$entry:$release+1]==$row.prompt[$home:$period+1]),
  whole_prefix_through_home:($p.reply[:$release+1]==$ref.gold[:$release+1]),
  home_entry:$p.home_entry,home_handoff:$p.home_handoff.event,
  context:[range($j;$entry+3) as $i|take($p;$i)],period_step:take($p;$release)} )|
 {rows:length,assistant_you:n(.first_you_auth),live_from_successor:n(.next_live),in_from_next:n(.next_in),
  exact_home_opener_text:n(.first_home_opener),entry_at_home:n(.entry_at_home),entry_at_foil:n(.entry_at_foil),
  entire_original_home:n(.entire_home_original),prefix_exact_through_home:n(.whole_prefix_through_home),
  handoff_status:(group_by([.home_entry.action,.home_handoff.status])|map({entry:.[0].home_entry.action,handoff:.[0].home_handoff.status,n:length})),
  witnesses:(group_by([.first_home_opener,.entry_at_home,.entry_at_foil,.whole_prefix_through_home])|map(.[0]))}
