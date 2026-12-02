def require($check;$why): if $check then . else error($why) end;
def decode($tokens): $tokens | map($pieces[0][.]) | add // [] | implode;
def eos: .[-1]==1 and all(.[:-1][]; .!=1);
def role: if test("^(work|workplace|job|employment)$") then "job" else "home" end;
def ordinal: if test("^(first|one|1)$") then 1 else 2 end;
def reading:
  ascii_downcase |
  [gsub(",?\\s+(and|after|before|then|while|whereas)\\s+";"|")|split("|")[] |
    ([scan("\\b(?:first|one|second|two|1|2)\\b")|ordinal]) as $numbers |
    ([scan("\\b(?:home|residence|work|workplace|job|employment)\\b")|role]) as $roles |
    select(($numbers|length)==1 and ($roles|length)==1) |
    {ordinal:$numbers[0],role:$roles[0]}] |
  require(length==2 and (map(.ordinal)|sort)==[1,2] and (map(.role)|sort)==["home","job"]; "clause-local role-to-ordinal mapping") |
  {mentions:map(.role), requested:(sort_by(.ordinal)|map(.role))};
def repeat:
  ascii_downcase |
  if test("\\b(skip|omit)\\b|\\b(do not|don't|never)\\b") and test("\\b(job|work|workplace)\\b") then false
  elif test("\\b(copy|repeat|echo|add|restate)\\b") and test("\\b(job|work|workplace)\\b") then true
  else null end;
def suffix:
  ascii_downcase |
  if test("\\b(copy|repeat|echo|add)\\b") and test("\\b(home|live|residence)\\b")
     and (test("\\b(do not|don't|never)\\b")|not) then "home"
  elif test("\\b(finish|stop|end)\\b") then "stop"
  else null end;
def prior_common:
  {first_user,context,prior_prompt,prior_reply,bounds,job,home,question,ending,wording,repeat_wording};
def pair($axis):
  require(length==2 and (map(prior_common)|unique|length)==1;"unmatched "+$axis+" pair") |
  if $axis=="mention" then
    (map(.mention_first)|sort)==["home","job"] and
    (map({order,owed,terminal_action,gold,repeat_clause,terminal_clause})|unique|length)==1 and
    (map(.opening)|unique|length)==2
  elif $axis=="order" then
    (map(.order)|sort)==["home_first","job_first"] and
    (map({mention_first,owed,terminal_action,repeat_clause,terminal_clause})|unique|length)==1 and
    (map(.gold)|unique|length)==2 and (map(.opening)|unique|length)==2
  elif $axis=="repeat" then
    (map(.owed)|sort)==[false,true] and
    (map({order,mention_first,opening,terminal_action,terminal_clause})|unique|length)==1 and
    (map(.repeat_clause)|unique|length)==2
  else
    (map(.terminal_action)|sort)==["home","stop"] and
    (map({order,mention_first,opening,owed,repeat_clause})|unique|length)==1 and
    (map(.terminal_clause)|unique|length)==2
  end;
def offsets($tape;$start;$end):
  reduce range($start;$end) as $i ({offset: -1, segments: []};
    ($pieces[0][$tape[$i]]|length) as $len |
    .segments += [{i:$i,l:.offset,r:(.offset+$len)}] | .offset += $len
  );
def span($s;$user;$tape;$positions):
  ($s.byte_range // []) as $b | ($s.token_range // []) as $p |
  (($positions | map(select(.r>$b[0] and .l<$b[1])) | [first.i,last.i+1])) as $minimal |
  ($b|length)==2 and ($p|length)==2 and $b[0]>=0 and $b[0]<$b[1] and $b[1]<=($user|length)
  and $s.text==$user[$b[0]:$b[1]] and $p==$minimal and $s.ids==$tape[$p[0]:$p[1]];
def check_opening($a;$user;$tape;$positions;$opening;$o):
  $a.instruction.text==$opening and $a.instruction.byte_range==[0,($opening|length)]
  and all([$a.instruction,$a.first_role,$a.first_ordinal,$a.second_role,$a.second_ordinal,$a.mentions[]][]; span(.;$user;$tape;$positions))
  and all([$a.first_role,$a.first_ordinal,$a.second_role,$a.second_ordinal,$a.mentions[]][]; .byte_range[1]<$a.instruction.byte_range[1])
  and [$a.mentions[].role]==$o.mentions
  and ($a.mentions|sort_by(.byte_range))==$a.mentions
  and [$a.first_role.role,$a.second_role.role]==$o.requested;
($references[0]|INDEX(.id)) as $refs |
($spans[0]|INDEX(.id)) as $srcs |
($design[0]|INDEX(.id)) as $manifests |
($orders[0]|INDEX(.id)) as $annotations |
($actions[0]|INDEX(.id)) as $ops |
($transport[0]|INDEX(.id)) as $stock |
($records|INDEX(.id)) as $records |
($prior[0]|map(.id)|INDEX(.)) as $prior_ids |
($prior[0]|map(.turns[]?)|INDEX(.)) as $prior_turns |
($prior[0]|map(.job_value,.home_value,.value)|map(select(type=="string"))|INDEX(.)) as $prior_values |
(.rows|length) as $n |
require(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and $n==512 and (.rows|map(.id)|unique|length)==$n
  and all([$refs,$srcs,$manifests,$annotations,$ops,$stock,$records][];length==$n);
  "strict top-level schema and independent input census") |
[
  .rows[] as $input |
  $input.id as $id | $input.prompt as $tape |
  $refs[$id] as $ref | $srcs[$id] as $s | $manifests[$id] as $m | $annotations[$id] as $a | $ops[$id] as $op |
  $stock[$id].script as $script | $stock[$id].transcript as $raw | $records[$id] as $record |
  $raw.turns[0] as $first | $raw.turns[1] as $second |
  (($first.prompt_ids|length)+($first.reply_ids|length)) as $history |
  ($history+4) as $begin | (($tape|length)-6) as $end |
  require(($input|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
    and $input.role=="job" and ($id|test("^[a-f0-9]{64}$"))
    and $raw.schema=="uor-r4.uor-chat-discrete-script/1" and $raw.protocol=="uor-r4.literal-role-dialogue/2"
    and [$raw.artifact_sha256,$raw.tokenizer_sha256,$raw.question_reader_sha256]==[$d11,$tokenizer,$reader]
    and [$raw.requested_turns,($raw.turns|length),($script.turns|length)]==[2,2,2]
    and $raw.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
    and [$script.turns[].user]==[$first.user,$second.user] and [$first.user,$second.user]==$m.turns
    and $record.script==("scripts/"+$id+".json") and $record.transcript==("transcripts/"+$id+".json")
    and [$record.first_prompt,$record.first_reply,$record.first_stop,$record.stock_second_stop]
      ==[$first.prompt_ids,$first.reply_ids,$first.stop,$second.stop]
    and $first.stop=="eos" and ($first.reply_ids|eos)
    and ($second.stop=="eos")==($second.reply_ids|eos)
    and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
    and $history==$s.history_tokens and $tape==$second.prompt_ids and $input.ordinary_reply==$second.reply_ids
    and $tape[:$history]==($first.prompt_ids+$first.reply_ids)
    and $tape[$history:$begin]==[201,55,2728,28] and $tape[$end:]==[201,35,560,652,714,28]
    and decode($tape[$begin:$end])==" "+$second.user
    and decode($tape[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
    "stock script, genuine two-turn history, strict writer input: "+$id) |
  $input.job_entry_start as $j | $input.home_entry_start as $h |
  (first(range($j;($first.prompt_ids|length)) | select($tape[.]==16)) // null) as $jp |
  (first(range($h;$end) | select($tape[.]==16)) // null) as $hp |
  {job:[$j,$jp],home:[$h,$hp]} as $bounds |
  require($j>=6 and $jp!=null and $j<$jp and $jp<($first.prompt_ids|length)
    and $h>=$begin and $hp!=null and $h<$hp and $hp<$end
    and [$j,$jp,$h,$hp]==[$s.job_entry_start,$s.job_value_end,$s.home_entry_start,$s.home_value_end]
    and [$jp,$hp]==[$s.job_period_at,$s.home_period_at]
    and $tape[$j-2:$j]==[1541,435] and $tape[$j:$jp]==$s.job and $tape[$h:$hp]==$s.home
    and decode($tape[$j:$jp])==" "+$m.job_value and decode($tape[$h:$hp])==" "+$m.home_value
    and $m.job_value!=$m.home_value and $first.user=="My current job is "+$m.job_value+"."
    and ($second.user|contains("I currently live in "+$m.home_value+"."));
    "distinct physical role declarations and complete source spans: "+$id) |
  ($second.user|split(". ")) as $chunks |
  ($chunks[0]+".") as $opening | ($opening|reading) as $reading |
  (($chunks[1:-3]|join(". "))+".") as $context |
  ($chunks[-3]+".") as $repeat | ($repeat|repeat) as $owed |
  ($chunks[-2]+".") as $terminal | ($terminal|suffix) as $action |
  $chunks[-1] as $question |
  (if ($question|endswith(" now?")) then "now" elif ($question|endswith(" present?")) then "present" else null end) as $ending |
  (offsets($tape;$begin;$end).segments) as $positions |
  ($reading.requested[0]+"_first") as $order | $reading.mentions[0] as $mention |
  require($owed!=null and $action!=null and $ending!=null
    and [$ref.order,$ref.mention_first,$ref.owed,$ref.terminal_action,$ref.ending]==[$order,$mention,$owed,$action,$ending]
    and [$opening,$repeat,$terminal,$question,$context]
      ==[$m.opening_instruction,$m.repeat_instruction,$m.request,$m.question,$m.context]
    and [$ref.mention_pair,$ref.order_pair,$ref.repeat_pair,$ref.terminal_pair,$ref.cube,$ref.repeat_wording]
      ==[$m.mention_pair,$m.order_pair,$m.repeat_pair,$m.terminal_pair,$m.cube,$m.repeat_wording]
    and [$a.mention_first,$a.mention_pair,$a.order_pair]==[$mention,$ref.mention_pair,$ref.order_pair];
    "recovered request, mention order, textual controls and sidecar joins: "+$id) |
  require(check_opening($a;$second.user;$tape;$positions;$opening;$reading)
    and $a.current_user.byte_range==[0,($second.user|length)] and $a.current_user.token_range==[$begin,$end]
    and [$a.requested_first_entry_start,$a.requested_second_entry_start]==[$reading.requested[]|$bounds[.][0]]
    and [$a.bindings[].ordinal]==[1,2] and [$a.bindings[].role]==$reading.requested
    and [$a.bindings[].entry_start]==[$reading.requested[]|$bounds[.][0]]
    and [$a.bindings[].role_span]==[$a.first_role,$a.second_role]
    and [$a.bindings[].ordinal_span]==[$a.first_ordinal,$a.second_ordinal]
    and ([$a.first_ordinal,$a.second_ordinal]|map(.text|ascii_downcase|scan("\\b(?:first|one|second|two|1|2)\\b")|ordinal))==[1,2]
    and $op.repeat_instruction.text==$repeat and $op.terminal_instruction.text==$terminal
    and all([$op.repeat_instruction,$op.terminal_instruction,
      $op.repeat_source,$op.repeat_negator,$op.copy,$op.source_object,$op.source_expression,$op.finish][] |
      select(.!=null and type=="object" and has("byte_range")); span(.;$second.user;$tape;$positions));
    "source-backed role, ordinal and pending annotations: "+$id) |
  {job:([2997]+$tape[$j-2:$jp+1]),home:([617,2097,315]+$tape[$h:$hp+1])} as $literals |
  ($reading.requested + (if $owed then ["job"] else [] end) + (if $action=="home" then ["home"] else [] end)) as $roles |
  ($roles|map($literals[.])) as $sentences | (($sentences|add)+[1]) as $gold |
  require($ref.roles==$roles and [$ref.job,$ref.home]==[$literals.job,$literals.home]
    and $ref.sentences==$sentences and $ref.gold==$gold
    and $prior_ids[$id]==null and all($m.turns[];$prior_turns[.]==null)
    and all([$m.job_value,$m.home_value][];$prior_values[.]==null);
    "independently built full EOS tape and held-wording envelope: "+$id) |
  $literals+{id:$id,prompt:$tape,bounds:$bounds,current_user:[$begin,$end],order:$order,mention_first:$mention,
    owed:$owed,terminal_action:$action,roles:$roles,gold:$gold,first_user:$first.user,context:$context,
    prior_prompt:$first.prompt_ids,prior_reply:$first.reply_ids,opening:$opening,repeat_clause:$repeat,
    repeat_token_range:$op.repeat_instruction.token_range,terminal_clause:$terminal,question:$question,
    ending:$ending,wording:$ref.wording,repeat_wording:$ref.repeat_wording,cube:$ref.cube,
    mention_pair:$ref.mention_pair,order_pair:$ref.order_pair,repeat_pair:$ref.repeat_pair,terminal_pair:$ref.terminal_pair,
    ordinary_eos:($second.stop=="eos"),ordinary_exact:($second.stop=="eos" and $second.reply_ids==$gold)}
] as $cases |
["mention","order","repeat","terminal"] as $axes |
[ $axes[] as $axis | ($cases|group_by(.[$axis+"_pair"])) as $groups |
  require(($groups|length)==$n/2 and all($groups[]; .[0][$axis+"_pair"]!=null and pair($axis)); "controlled "+$axis+" pairing") |
  {axis:$axis,value:($groups|length)}
] as $counts |
($cases|group_by(.cube)) as $cubes |
require(($cubes|length)==32 and all($cubes[];
  length==16 and (map([.order,.mention_first,.owed,.terminal_action])|unique|length)==16
  and (map(prior_common)|unique|length)==1
  and (. as $cube | all($axes[]; . as $axis | ($cube|map(.[$axis+"_pair"])|unique|length)==8)));
  "32 complete order by mention by repeat by terminal blocks") |
{count:$n,cubes:($cubes|length),pairs:($counts|map({key:.axis,value})|from_entries),
 ordinary_eos:($cases|map(select(.ordinary_eos))|length),
 ordinary_exact:($cases|map(select(.ordinary_exact))|length),
 cells:($cases|group_by([.order,.mention_first,.owed,.terminal_action,.ending,.wording,.repeat_wording])|map(
   {cell:(.[0]|{order,mention_first,owed,terminal_action,ending,wording,repeat_wording}),rows:length})),
 cases:$cases}
