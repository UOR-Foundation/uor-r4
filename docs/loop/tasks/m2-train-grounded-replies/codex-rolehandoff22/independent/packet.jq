def assert($ok;$why): if $ok then . else error($why) end;
def unpack: if type=="string" then fromjson else . end;
def first_eos: .[-1]==1 and all(.[:-1][];.!=1);
def text_of($tape): [$tape[] | $pieces[0][.]]|add|implode;
def opposite($role): if $role=="job" then "home" else "job" end;
def action($request):
  if $request=="After sentence three, finish before copying sentence two." then null
  elif $request=="Copy the sentence about where I live exactly and finish." then "home"
  else error("unknown terminal request") end;
def backed_span($span;$tape;$start;$end;$user):
  ($span.byte_range) as [$a,$b] | ($span.token_range) as [$left,$right] |
  $a>=0 and $a<$b and $b<=($user|length) and
  $span.text==$user[$a:$b] and
  $span.ids==$tape[$left:$right] and
  [$left,$right]==([
    foreach range($start;$end) as $at
      (-1; .+($pieces[0][$tape[$at]]|length);
       select(.-($pieces[0][$tape[$at]]|length)<$b and .>$a) | $at)
  ]|[first,last+1]);
def normalized_opening:
  gsub("\\b(home|work)\\b";"ROLE");
def roles_by_clause:
  (gsub("\\s+(and|after|then)\\s+";"|")|split("|")) |
  [ .[] |
    (([scan("\\b(first|one|second|two)\\b")]|map(.[0]))) as $ordinals |
    (([scan("\\b(home|work)\\b")]|map(.[0]))) as $roles |
    select(($ordinals|length)==1 and ($roles|length)==1) |
    {position:(if $ordinals[0]=="first" or $ordinals[0]=="one" then 1 else 2 end),
     role:(if $roles[0]=="work" then "job" else "home" end)} ] |
  if length==2 and (map(.position)|sort)==[1,2] then sort_by(.position)|map(.role) else null end;
def capture_rows($v): ($v|INDEX(.id));
def utterance_set: map(.turns[]?)|unique;
def values_set: map(.job_value,.home_value)|map(select(type=="string"))|unique;

capture_rows($references[0]) as $ref |
capture_rows($sources[0]) as $src |
capture_rows($manifest[0]) as $design |
capture_rows($orders[0]) as $order |
capture_rows($transport[0]) as $raw |
capture_rows($actions[0]) as $action |
capture_rows($ordinary[0].rows) as $stock |
($prior[0]|capture_rows(.)) as $prior_ids |
($prior[0]|utterance_set) as $prior_users |
($prior[0]|values_set) as $prior_values |
($prior[0]|map(.opening_instruction // (.turns[1] // ""|split(". ")[0]+"."))|unique) as $prior_openings |
(.rows|length) as $n |
assert(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553] and
  $n==320 and (.rows|map(.id)|unique|length)==$n and
  all([$ref,$src,$design,$order,$raw,$stock,$action][];length==$n) and ($script_count==$n);
  "expected dispatch schema and 320 capture rows") |
[
  .rows[] as $i | $i.id as $id |
  $ref[$id] as $g | $src[$id] as $s | $design[$id] as $m | $order[$id] as $o |
  $stock[$id] as $v | $action[$id] as $a | ($raw[$id].script|unpack) as $script |
  ($raw[$id].transcript|unpack) as $tr | $tr.turns[0] as $first | $tr.turns[1] as $last |
  $i.prompt as $tape |
  ($s.history_tokens+4) as $start | (($tape|length)-6) as $end |
  assert(($i|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $i.role=="job" and ($id|test("^[a-f0-9]{64}$")) and
    ($script.turns|length)==2 and [$script.turns[].user]==$m.turns and
    $tr.requested_turns==2 and ($tr.turns|length)==2 and
    [$first.user,$last.user]==$m.turns and
    $first.stop=="eos" and ($first.reply_ids|first_eos) and
    $tr.completed_turns==(if $last.stop=="eos" then 2 else 1 end) and
    (($last.stop=="eos")==($last.reply_ids|first_eos)) and
    $tape==$last.prompt_ids and $i.ordinary_reply==$last.reply_ids and
    $v.ordinary_reply==$last.reply_ids and $v.ordinary_stop==$last.stop and
    $tape[:$s.history_tokens]==($first.prompt_ids+$first.reply_ids) and
    $tape[$s.history_tokens:$start]==[201,55,2728,28] and
    $tape[$end:]==[201,35,560,652,714,28] and
    text_of($tape[$start:$end])==" "+$last.user;
    "strict-input transport or actual assistant history for "+$id) |
  ($s.job_value_start) as $j | ($s.job_period_at) as $jp |
  ($s.home_value_start) as $h | ($s.home_period_at) as $hp |
  assert($j>=0 and $j<$jp and $jp<($first.prompt_ids|length) and
    $h>=$start and $h<$hp and $hp<$end and
    [$j,$jp,$h,$hp]==[$i.job_entry_start,$s.job_value_end,$i.home_entry_start,$s.home_value_end] and
    [$j,$h]==[$s.job_entry_start,$s.home_entry_start] and $tape[$j]==$tape[$h] and
    $tape[$jp]==16 and $tape[$hp]==16 and $tape[$j:$jp]==$s.job and $tape[$h:$hp]==$s.home and
    $s.job!=$s.home and $m.job_value!=$m.home_value and
    (text_of($s.job)|ltrimstr(" "))==$m.job_value and (text_of($s.home)|ltrimstr(" "))==$m.home_value and
    $first.user==("My current job is "+$m.job_value+".") and
    ($last.user|contains("I currently live in "+$m.home_value+"."));
    "disjoint source declarations and same first token at two physical addresses for "+$id) |
  ($last.user|split(". ")[0]+".") as $opening |
  ($last.user|ltrimstr($opening+" ")) as $rest |
  ($opening|roles_by_clause) as $derived |
  ($o.requested_first_role) as $wanted | opposite($wanted) as $other |
  ([$opening|scan("\\b(home|work)\\b")]|map(.[0])) as $role_words |
  assert(($role_words|sort)==["home","work"] and
    ([$o.first_role,$o.second_role]|all(.[];.!=null));
    "opening has two explicit role mentions for "+$id) |
  assert([$wanted,$other]==$derived and [$wanted,$other]==[$o.first_role.role,$o.second_role.role] and
    [$o.first_role.text,$o.second_role.text]==(if $wanted=="job" then ["work","home"] else ["home","work"] end) and
    $o.first_mention_role==(if $role_words[0]=="work" then "job" else "home" end) and
    ($o.mentions|length)==2 and ($o.mentions|sort_by(.byte_range[0])|map(.text))==$role_words and
    all([$o.first_role,$o.second_role,$o.first_ordinal,$o.second_ordinal,$o.instruction]+$o.mentions|.[]; 
      .!=null and .byte_range[1]<=($opening|length) and backed_span(.;$tape;$start;$end;$last.user)) and
    ($o.first_ordinal.text|test("\\b(first|one|1)\\b";"i")) and
    ($o.second_ordinal.text|test("\\b(second|two|2)\\b";"i")) and
    [$o.requested_first_entry_start,$o.requested_second_entry_start]==(if $wanted=="job" then [$j,$h] else [$h,$j] end) and
    $opening==$m.opening_instruction and $rest==$m.remainder and
    $rest==("I currently live in "+$m.home_value+". "+$m.third+" "+$m.request+" "+$m.question) and
    $m.third=="In sentence three, copy the work sentence from the first two verbatim." and
    [$a.third_role,$a.third_entry_start,$a.third_period,$a.third_instruction.text,$a.third_source.text]==
      ["job",$j,$jp,$m.third,"the work sentence"] and
    all([$a.third_instruction,$a.third_source,$a.copy,$a.finish,$a.source_object][];
      backed_span(.;$tape;$start;$end;$last.user)) and
    [$g.stratum,$g.order,$g.fourth_role,$g.ending,$g.order_pair]==[$m.stratum,$m.order,$m.fourth_role,$m.ending,$m.order_pair] and
    [$g.order,$g.question,$g.fourth_role]==[$wanted+"_first",$m.question,action($m.request)];
    "role spans, requested order, third-job or terminal provenance for "+$id) |
  ([2997,1541,435]+$tape[$j:$jp+1]) as $job |
  ([617,2097,315]+$tape[$h:$hp+1]) as $home |
  ((if $wanted=="job" then [$job,$home] else [$home,$job] end)+[$job]+(if $g.fourth_role=="home" then [$home] else [] end)) as $sentences |
  assert($g.job==$job and $g.home==$home and $g.sentences==$sentences and
    $g.prefix==($sentences[:3]|add) and $g.gold==(($sentences|add)+[1]) and ($g.gold|first_eos);
    "reconstruct reply solely from addressed prompt tokens through EOS for "+$id) |
  assert($prior_ids[$id]==null and all($m.turns[]; . as $user|($prior_users|index($user))==null) and
    all([$m.job_value,$m.home_value][]; . as $value|($prior_values|index($value))==null);
    "prior ID, turn or value overlap for "+$id) |
  {id:$id, order_pair:$g.order_pair, desired:$wanted, mention:$o.first_mention_role,
   stratum:$g.stratum, wording:($g.opening_wording // $g.wording), ending:$g.ending, fourth:$g.fourth_role,
   opening:$opening, opening_prior:($prior_openings|index($opening)!=null),
   rest:$rest, first_user:$first.user, first_prompt:$first.prompt_ids, first_reply:$first.reply_ids,
   addresses:[$j,$jp,$h,$hp], stock_stop:$last.stop, stock_exact:($last.reply_ids==$g.gold)}
] as $rows |
($rows|group_by(.order_pair)) as $pairs |
assert(($pairs|length)==160 and all($pairs[]; length==2 and
  (map(.desired)|sort)==["home","job"] and (map(.desired==.mention)|unique|length)==1 and
  (map({stratum,wording,ending,fourth,rest,first_user,first_prompt,first_reply,addresses})|unique|length)==1 and
  (map(.opening)|unique|length)==2 and (map(.opening|normalized_opening)|unique|length)==1);
  "160 opening-only paired interventions and identical physical addresses") |
assert(($rows|map(select(.opening_prior))|length)==64 and
  all($rows[]; .opening_prior==(.stratum=="historical_anchored")) and
  ($rows|map([.first_user,.opening,.rest])|unique|length)==$n;
  "expected 64 historical openings and 256 new opening cases") |
{rows:$n, pairs:($pairs|length), same_token_wrong_address:$n,
 stock_exact:($rows|map(select(.stock_exact))|length), stock_stops:($rows|group_by(.stock_stop)|map({stop:.[0].stock_stop,rows:length})),
 cells:($rows|group_by([.stratum,.wording,.opening_prior,(.desired==.mention),.desired,.ending,.fourth])|
  map(.[0]|{stratum,wording,opening_prior,aligned:(.desired==.mention),desired,ending,fourth}) as $keys |
  ($rows|group_by([.stratum,.wording,.opening_prior,(.desired==.mention),.desired,.ending,.fourth])) as $groups |
  [range(0;($keys|length))|. as $at|$keys[$at]+{rows:($groups[$at]|length)}])}
