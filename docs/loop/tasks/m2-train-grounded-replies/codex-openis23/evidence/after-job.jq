def decode: if .==null then null elif .==1 then "<EOS>" else $vocab[0][.]|implode end;
def step($p;$i):
 $p.steps[$i] | if .==null then null else {index,emitted,piece:(.emitted|decode),source,incoming_cursor,form,entry,action} end;
def hist: group_by(.)|map({value:.[0],n:length});
($refs[0]|INDEX(.id)) as $g |
map(select(.baseline.passes[0].job_open!=null) | . as $row|$g[.id] as $ref |
 .baseline.passes[0] as $p|($ref.gold|index(16)) as $end|
 [$p.miss_events[]|select(.resolution=="unresolved")|[.index,.form]]|unique as $miss|
 $p.steps[$end+1].source as $a |
 {id:$row.id,gold_job_period:$end,correct_job_sentence:($p.reply[:($end+1)]==$ref.gold[:($end+1)]),
  correct_job_sources:([$p.steps[3:($end+1)][].source]==[range(($p.job_open.job_entry_start);($p.job_open.job_entry_start)+$end-2)]),
  assistant_address:($a!=null and $a>=($ref.first_prompt|length) and $a+1<($ref.first_prompt+$ref.first_reply|length)),
  expected_next_source:(if $a==null then null else $a+1 end),
  tape_next_piece:(if $a==null then null else $row.prompt[$a+1]|decode end),
  period:step($p;$end),you:step($p;$end+1),next:step($p;$end+2),gate:$p.home_gate,unresolved:$miss,retried:$row.baseline.empty_read_retry}) |
 {offers:length,patterns:(map([.correct_job_sentence,.correct_job_sources,.you.piece,.next.piece,.you.source==.next.source,
  .assistant_address,.tape_next_piece,.gate.phase,.gate.opener_matched,.retried])|hist),
 unresolved_indices:(map(.unresolved)|hist), examples:(group_by([.next.piece,.retried])|map(.[0]))}
