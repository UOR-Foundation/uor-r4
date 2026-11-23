def check($ok; $why): if $ok then . else error($why) end;
def parse: if type=="string" then fromjson else . end;
def eos: .[-1]==1 and all(.[:-1][]; .!=1);
def text_of($tokens): $tokens|map($pieces[0][.])|add|implode;
def opening_roles($opening):
  [$opening|gsub(",?\\s+(and|after|then|while)\\s+";"|")|split("|")[] |
    ([scan("\\b(first|one|second|two)\\b")|.[0]]) as $ordinals |
    ([scan("\\b(home|work)\\b")|.[0]]) as $roles |
    select(($ordinals|length)==1 and ($roles|length)==1) |
    {position:(if $ordinals[0]=="first" or $ordinals[0]=="one" then 1 else 2 end),
     role:(if $roles[0]=="work" then "job" else "home" end)}] |
   sort_by(.position) | if map(.position)==[1,2] then map(.role) else null end;

($references[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $sources |
($manifest[0]|INDEX(.id)) as $design |
($relation_spans[0].rows|INDEX(.id)) as $relation_annotations |
($transport[0]|INDEX(.id)) as $raw |
($prior[0]|INDEX(.id)) as $prior_ids |
($prior[0]|map(.turns[]?)|INDEX(.)) as $prior_turns |
($prior[0]|map(.job_value,.home_value)|map(select(type=="string"))|INDEX(.)) as $prior_values |
($prior[0]|map(.opening_instruction // (.turns[1] // ""|split(". ")[0]+"."))|INDEX(.)) as $prior_openings |
(.rows|length) as $n |
check(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and $n>0 and $n%2==0 and (.rows|map(.id)|unique|length)==$n
  and all([$gold,$sources,$design,$raw,$relation_annotations][];length==$n); "strict packet and capture census") |
[
  .rows[] as $i | $i.id as $id |
  $gold[$id] as $g | $sources[$id] as $s | $design[$id] as $m | $i.prompt as $tape |
  ($raw[$id].script|parse) as $script | ($raw[$id].transcript|parse) as $tr |
  $tr.turns[0] as $first | $tr.turns[1] as $second |
  ($s.history_tokens+4) as $current | (($tape|length)-6) as $fence |
  check(($i|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
    and $i.role=="job" and ($id|test("^[a-f0-9]{64}$"))
    and $tr.requested_turns==2 and ($tr.turns|length)==2 and ($script.turns|length)==2
    and [$script.turns[].user]==[$first.user,$second.user] and [$first.user,$second.user]==$m.turns
    and $first.stop=="eos" and ($first.reply_ids|eos)
    and ($second.stop=="eos")==($second.reply_ids|eos)
    and $tape==$second.prompt_ids and $i.ordinary_reply==$second.reply_ids
    and $tape[:$s.history_tokens]==($first.prompt_ids+$first.reply_ids)
    and $tape[$s.history_tokens:$current]==[201,55,2728,28]
    and $tape[$fence:]==[201,35,560,652,714,28]
    and text_of($tape[$current:$fence])==" "+$second.user;
    "strict schema, EOS or real stock transport: "+$id) |
  $i.job_entry_start as $j | $s.job_period_at as $jp | $i.home_entry_start as $h | $s.home_period_at as $hp |
  check($j>=6 and $j<$jp and $jp<($first.prompt_ids|length)
    and $h>=$current and $h<$hp and $hp<$fence
    and [$jp,$hp]==[$s.job_value_end,$s.home_value_end]
    and [$j,$h]==[$s.job_entry_start,$s.home_entry_start] and $tape[$j]==$tape[$h]
    and $tape[$jp]==16 and $tape[$hp]==16
    and $tape[$j:$jp]==$s.job and $tape[$h:$hp]==$s.home
    and text_of($tape[$j:$jp])==" "+$m.job_value and text_of($tape[$h:$hp])==" "+$m.home_value
    and $m.job_value!=$m.home_value and $tape[$j-2:$j]==[1541,435]
    and $first.user=="My current job is "+$m.job_value+"."
    and ($second.user|contains("I currently live in "+$m.home_value+"."));
    "original user job declaration, home and physical periods: "+$id) |
  [range($hp+1;$fence) as $at | select($tape[$at]==$tape[$j-2]) | $at] as $rivals |
  check(($rivals|length)==1 and $tape[$rivals[0]+1]!=435 and $tape[$fence-1]==33 and
    ($tape[$fence-2]==960 or $tape[$fence-2]==2911) and
    (if $tape[$fence-2]==960 then $g.ending=="now" else $g.ending=="present" end);
    "one different-address relation token and final question address: "+$id) |
  $relation_annotations[$id] as $rel |
  check([$rel.relation.token_range,$rel.connector.token_range,$rel.decoy.token_range,$rel.question_word.token_range]
    ==[[$j-2,$j-1],[$j-1,$j],[$rivals[0],$rivals[0]+1],[$fence-2,$fence-1]]
    and [$rel.relation.ids,$rel.connector.ids,$rel.decoy.ids,$rel.question_word.ids]
    ==[[1541],[435],[1541],[$tape[$fence-2]]]
    and [$rel.first_prompt_end,$rel.history_end]==[($first.prompt_ids|length),$s.history_tokens]
    and $rel.relation_fence=="original_user" and $rel.decoy_fence=="current_user"
    and ($rel.rivals|map([.at,.id,.fence,.followed_by_connector]))==[[$rivals[0],1541,"current_user",false]]
    and [$rel.decoy_previous.id,$rel.decoy_next.id]==[$tape[$rivals[0]-1],$tape[$rivals[0]+1]];
    "capture relation and decoy sidecars agree with independent raw addresses: "+$id) |
  ($second.user|split(". ")[0]+".") as $opening |
  ($second.user|ltrimstr($opening+" ")) as $rest |
  opening_roles($opening) as $order |
  check($order!=null and $g.order==$order[0]+"_first" and
    $opening==$m.opening_instruction and $rest==$m.remainder and
    $m.third=="In sentence three, copy the work sentence from the first two verbatim." and
    ($rest|endswith($m.third+" "+$m.request+" "+$m.question)) and
    $g.fourth_role==(if $m.request=="After sentence three, finish before copying sentence two." then null
      elif $m.request=="Copy the sentence about where I live exactly and finish." then "home"
      else "unknown" end) and
    [$g.stratum,$g.order,$g.fourth_role,$g.ending,$g.order_pair]==[$m.stratum,$m.order,$m.fourth_role,$m.ending,$m.order_pair];
    "pair order, third copy and fourth terminal request: "+$id) |
  {job:([2997]+$tape[$j-2:$jp+1]),home:([617,2097,315]+$tape[$h:$hp+1])} as $by_role |
  ($order+["job"]+(if $g.fourth_role=="home" then ["home"] else [] end)|map($by_role[.])) as $sentences |
  check($g.job==$by_role.job and $g.home==$by_role.home and $g.sentences==$sentences
    and $g.prefix==($sentences[:3]|add) and $g.gold==(($sentences|add)+[1])
    and $prior_ids[$id]==null and all($m.turns[]; $prior_turns[.]==null)
    and all([$m.job_value,$m.home_value][]; $prior_values[.]==null);
    "literal reference or prior exact overlap: "+$id) |
  {id:$id,pair:$g.order_pair,order:$g.order,ending:$g.ending,fourth:$g.fourth_role,
   stratum:$g.stratum,wording:$g.wording,opening:$opening,historical:($prior_openings[$opening]!=null),
   alignment:($g.mention_order=="aligned"),rest:$rest,first_user:$first.user,
   first_prompt:$first.prompt_ids,first_reply:$first.reply_ids,read_bounds:[$j,$jp,$h,$hp],
   relation_source:$j-2,connector_source:$j-1,decoy_source:$rivals[0],question_source:$fence-2,
   ordinary_eos:($second.stop=="eos"),ordinary_exact:($i.ordinary_reply==$g.gold)}
] as $rows |
($rows|group_by(.pair)) as $pairs |
check(($pairs|length)==$n/2 and all($pairs[]; length==2 and
  (map(.order)|sort)==["home_first","job_first"] and
  (map({ending,fourth,stratum,wording,alignment,rest,first_user,first_prompt,first_reply,read_bounds,
    relation_source,connector_source,decoy_source,question_source})|unique|length)==1 and
  (map(.opening)|unique|length)==2 and
  (map(.opening|gsub("\\b(home|work)\\b";"ROLE"))|unique|length)==1)
  and all($rows[]; .historical==(.stratum=="historical_anchored"));
  "opposite order is the only edit within each pair, new versus historical opening") |
{rows:$n,pairs:($pairs|length),same_token_wrong_addresses:($rows|length),
 historical:($rows|map(select(.historical))|length),held:($rows|map(select(.historical|not))|length),
 ordinary_eos:($rows|map(select(.ordinary_eos))|length),ordinary_exact:($rows|map(select(.ordinary_exact))|length),
 cells:($rows|group_by([.order,.stratum,.wording,.ending,.fourth,.alignment]) |
   map({cell:(.[0]|{order,stratum,wording,ending,fourth,alignment}),rows:length})),
 address_rows:($rows|map({id,relation_source,connector_source,decoy_source,question_source,read_bounds}))}
