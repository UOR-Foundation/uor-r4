def freq: group_by(.)|map({value:.[0],n:length});
def lookup($p;$i): first($p.job_carry.decisions[] | select(.index==$i) | .lookup) // null;
def mask_source: if .==null then null else del(.[21]) end;
($users[0]|INDEX(.id)) as $us|($gold[0]|INDEX(.id)) as $gs|
[.[] as $row | select($gs[$row.id].intent==$intent) |
 $row.baseline.passes[] as $a|($us[$row.id].baseline.passes|map(select(.empty_read==$a.empty_read))|first) as $u|
 select($u!=null and $a.job_value.event.status=="supplied" and $u.job_value.event.status=="supplied")|
 $a.job_value.event.index as $i|$a.steps[$i] as $at|$u.steps[$i] as $ut|
 lookup($a;$i+1) as $al|lookup($u;$i+1) as $ul|
 {id:$row.id,ending:$gs[$row.id].ending,empty_read:$a.empty_read, index:$i,
  event_index_equal:($i==$u.job_value.event.index),same_raw_prefix:($a.steps[:$i]==$u.steps[:$i]),
  same_proposal:($at.proposal_raw==$ut.proposal_raw),same_emission_except_address:(($at.raw|mask_source)==($ut.raw|mask_source)),
  distinct_address:($at.source!=$ut.source),same_token:($at.emitted==$ut.emitted),
  next_same_active_forms:($al.original_forms==$ul.original_forms),next_same_history:($al.history==$ul.history),
  next_assistant:{tier:$al.winner.tier,entry:$al.winner.entry,form:$al.winner.form},
  next_user:{tier:$ul.winner.tier,entry:$ul.winner.entry,form:$ul.winner.form},
  user_copy_streak:((($row.prompt|length)+3) as $addr |
    (($gs[$row.id].job|length)-3) as $len|
    (first(range(1;$len) as $k |select($u.steps[$i+$k].source!=$addr+$k)|$k) // $len)-1),
  post_first_value_tokens_to_period:(($gs[$row.id].job|length)-4)}] |
 {passes:length,comparisons:(group_by([.ending,.empty_read])|map({ending:.[0].ending,empty_read:.[0].empty_read,count:length,
  isolated:map(select(.event_index_equal and .same_raw_prefix and .same_proposal and .same_emission_except_address and .distinct_address and .same_token))|length,
  same_active:map(select(.next_same_active_forms))|length,same_history:map(select(.next_same_history))|length,
  next_read_pair:([.[]|[.next_assistant,.next_user]]|freq),
  user_followed_assistant_through_period:map(select(.user_copy_streak==.post_first_value_tokens_to_period))|length}))}
