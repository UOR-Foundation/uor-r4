def require($ok;$label):if $ok then . else error($label) end;
def err($a;$b):first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|[$i,$b[$i],$a[$i]])//null;
def view($step):$step|if .==null then null else {index,emitted,source,form,entry,action,incoming_cursor,lookup_cursor} end;
def wanted($g): (if $g.order=="home_first" then ["home","job"] else ["job","home"] end)
 + (if $g.owed then ["job"] else [] end)+(if $g.terminal_action=="home" then ["home"] else [] end);
def slot($p;$g;$s;$i;$role):
 [$p.steps[]|select(.emitted==16)|.index] as $periods|
 (if $i==0 then 0 elif $periods[$i-1]==null then null else $periods[$i-1]+1 end) as $start|
 $periods[$i] as $end|$g[$role] as $expected|
 [$s[$role+"_entry_start"],$s[$role+"_value_end"]] as $addresses|
 (if $start==null or $end==null then [] else $p.reply[$start:$end+1] end) as $text|
 (if $start==null or $end==null then [] else [$p.steps[$start+3:$end+1][]|.source] end) as $sources|
 {role:$role,start:$start,end:$end,text:($text==$expected),
 physical:($text==$expected and $sources==[range($addresses[0];$addresses[1]+1)]),
 addresses:$addresses,observed:$sources,opening:view(if $start!=null then $p.steps[$start] else null end)};
def phase($r;$g;$s;$roles):
 . as $p|($r.prompt+.reply) as $tape|
 require(.reply==[.steps[].emitted] and all(.steps[];.source==null or (.source>=0 and .source<($r.prompt|length)+.index and $tape[.source]==.emitted));"emitted source "+$r.id)|
 [range(0;($roles|length)) as $i|slot($p;$g;$s;$i;$roles[$i])] as $slots|
 slot($p;$g;$s;2;"job") as $repeat|
 ($slots[0].physical and $slots[1].physical) as $two|
 $slots[1].end as $second|
 (if $second==null then null else $second+1 end) as $next|
 err(.reply;$g.gold) as $bad|
 {exact:(.reply==$g.gold and .terminal=="eos"),exact_physical:(.reply==$g.gold and .terminal=="eos" and all($slots[];.physical)),
 wrong:$bad,wrong_step:view(if $bad!=null then .steps[$bad[0]] else null end),terminal,discarded,unresolved_missed,reply,
 retried_pass:.empty_read,first_two:$two,slots:$slots,third_job:$repeat,second_release:$next,
 after_two:view(if $next!=null then .steps[$next] else null end),
 branch_expected:$g.gold[($g.home|length)+($g.job|length)],
 branch_ok:($two and $next!=null and .steps[$next].emitted==$g.gold[$next]),
 terminal_lookup:(.third_period.state_lookup|if .==null then null else {index,winner:.winner.token,form:.winner.form,outcome,state} end),
 terminal_detail:(.third_period.state_lookup.index as $bank|if $bank==null then null else
   {index:$bank,n_periods:([.steps[:$bank][]|select(.emitted==16)]|length),next:[.steps[$bank:$bank+4][]|view(.)],
    gate:.fourth_home.gate,copy_start:.fourth_home.span.start,copy_stop:.fourth_home.span.stop,
    finish:.source_finish.status,exhaustion,release:.fourth_home.span.release_index} end),
  consumed:.instruction_carry.consume,queued:.source_finish.finish_queued_at,pending:(.pending_action//.role_handoff.pending_action),
 physical_terminal_offset:(if $g.owed then $repeat.end else $second end),
 opening:view(.steps[0]),opener_ok:(.steps[0].emitted==$g.gold[0]),
 opening_role:(if .steps[0].emitted==$g.job[0] then "job" elif .steps[0].emitted==$g.home[0] then "home" else "other" end),
 first_role:(.first_role|if .==null then null else del(.lookup) end),
 slot_trace:(.role_slot//.slot_binding//.first_role.slot_binding),
 opening_winner:.first_role.lookup.state_lookup.winner};
($refs[0]|INDEX(.id)) as $g|($spans[0]|INDEX(.id)) as $s|
require(length==($g|length) and (map(.id)|unique|length)==length;"census")|
map(. as $r|$g[.id] as $ref|$s[.id] as $src|
 require(($ref.owed|type)=="boolean" and ($ref.terminal_action=="home" or $ref.terminal_action=="stop") and
 ($ref.order=="home_first" or $ref.order=="job_first") and $src!=null;"invalid reference")|
 wanted($ref) as $roles| require(([$roles[]|$ref[.]]|add)+[1]==$ref.gold;"bad gold construction "+$r.id)|
 .baseline.passes as $ps|
 require((($ps|length)==1 or ($ps|length)==2) and .baseline.reply==$ps[-1].reply and
 ($ps[0].unresolved_missed==(($ps|length)==2)) and ($ps[0].discarded==(($ps|length)==2)) and ($ps[-1].discarded==false);"retry "+$r.id)|
 {id,order:$ref.order,owed:$ref.owed,terminal_action:$ref.terminal_action,
  ending:$ref.ending,stratum:$ref.stratum,wording:$ref.wording,repeat_wording:$ref.repeat_wording,
  mention_first:$ref.mention_first,mention_pair:$ref.mention_pair,gold:$ref.gold,order_pair:$ref.order_pair,repeat_pair:$ref.repeat_pair,terminal_pair:$ref.terminal_pair,passes:[$ps[]|phase($r;$ref;$src;$roles)]})
