def require($ok; $why): if $ok then . else error($why) end;
def parse: if type=="string" then fromjson else . end;
def eos: .[-1]==1 and all(.[:-1][]; .!=1);
def decoded($tokens): $tokens|map($pieces[0][.])|add|implode;
def normalized_opening: gsub("\\b(home|residence|work|workplace)\\b";"ROLE");
def opening_roles:
  [gsub(",?\\s+(and|after|then|while)\\s+";"|")|split("|")[] |
    ([scan("\\b(first|one|second|two)\\b")|.[0]]) as $ordinals |
    ([scan("\\b(home|residence|work|workplace)\\b")|.[0]]) as $roles |
    select(($ordinals|length)==1 and ($roles|length)==1) |
    {position:(if $ordinals[0]=="first" or $ordinals[0]=="one" then 1 else 2 end),
     role:(if $roles[0]=="work" or $roles[0]=="workplace" then "job" else "home" end)}] |
  sort_by(.position) | if map(.position)==[1,2] then map(.role) else null end;
def period_at($tape;$left;$fence):
  first(range($left;$fence) | select($tape[.]==16)) // null;
def opposite_order:
  length==2 and (map(.order)|sort)==["home_first","job_first"] and
  (map({owed,terminal_action,both_utterances:(.turns[0]),prior_prompt,prior_reply,repeat_clause,terminal_clause,question,context})|unique|length)==1 and
  (map(.opening|normalized_opening)|unique|length)==1 and
  (map(.opening)|unique|length)==2;
def opposite_repeat:
  length==2 and (map(.owed)|sort)==[false,true] and
  (map({order,terminal_action,opening,both_utterances:(.turns[0]),prior_prompt,prior_reply,terminal_clause,question,context})|unique|length)==1 and
  (map(.repeat_clause)|unique|length)==2;
def opposite_terminal:
  length==2 and (map(.terminal_action)|sort)==["home","stop"] and
  (map({order,owed,opening,both_utterances:(.turns[0]),prior_prompt,prior_reply,repeat_clause,question,context})|unique|length)==1 and
  (map(.terminal_clause)|unique|length)==2;
def repeat_owed:
  ascii_downcase |
  if test("\\b(skip|omit)\\b|\\b(do not|don't|never)\\b")
     and test("\\b(job|work)\\b") then false
  elif test("\\b(copy|repeat|echo|add|restate)\\b") and test("\\b(job|work)\\b") then true
  else null end;
def terminal_action:
  ascii_downcase |
  if test("\\b(copy|repeat|echo|add)\\b") and test("\\b(home|live)\\b")
    and (test("\\b(do not|don't|never|before)\\b")|not) then "home"
  elif test("\\b(finish|stop|end)\\b") then "stop"
  else null end;

($references[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $source |
($design[0]|INDEX(.id)) as $manifest |
($transport[0]|INDEX(.id)) as $original |
($prior[0]|map(.id)|INDEX(.)) as $prior_ids |
($prior[0]|map(.turns[]?)|INDEX(.)) as $prior_turns |
($prior[0]|map(.job_value,.home_value,.value)|map(select(type=="string"))|INDEX(.)) as $prior_values |
(.rows|length) as $count |
require(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and $count==512 and (.rows|map(.id)|unique|length)==$count
  and all([$gold,$source,$manifest,$original][]; length==$count);
  "sealed strict schema/census") |
[
  .rows[] as $input | $input.id as $id | $input.prompt as $tape |
  $gold[$id] as $ref | $source[$id] as $s | $manifest[$id] as $m |
  ($original[$id].script|parse) as $script | ($original[$id].transcript|parse) as $stock |
  $stock.turns[0] as $first | $stock.turns[1] as $second |
  (($first.prompt_ids|length)+($first.reply_ids|length)) as $history |
  ($history+4) as $current | (($tape|length)-6) as $fence |
  require(($input|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
    and $input.role=="job" and ($id|test("^[a-f0-9]{64}$"))
    and $stock.schema=="uor-r4.uor-chat-discrete-script/1" and $stock.protocol=="uor-r4.literal-role-dialogue/2"
    and [$stock.artifact_sha256,$stock.tokenizer_sha256,$stock.question_reader_sha256]==[$d11,$tokenizer,$reader]
    and [$stock.requested_turns,($stock.turns|length),($script.turns|length)]==[2,2,2]
    and $stock.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
    and [$script.turns[].user]==[$first.user,$second.user] and [$first.user,$second.user]==$m.turns
    and $first.stop=="eos" and ($first.reply_ids|eos)
    and ($second.stop=="eos")==($second.reply_ids|eos)
    and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
    and $history==$s.history_tokens and $tape==$second.prompt_ids and $input.ordinary_reply==$second.reply_ids
    and $tape[:$history]==($first.prompt_ids+$first.reply_ids)
    and $tape[$history:$current]==[201,55,2728,28]
    and $tape[$fence:]==[201,35,560,652,714,28]
    and decoded($tape[$current:$fence])==" "+$second.user
    and decoded($tape[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
    "real ordinary stock transcript, fence, hashes and strict schema: "+$id) |
  $input.job_entry_start as $j | $input.home_entry_start as $h |
  period_at($tape;$j;($first.prompt_ids|length)) as $jp |
  period_at($tape;$h;$fence) as $hp |
  require($j>=6 and $j<$jp and $jp<($first.prompt_ids|length)
    and $h>=$current and $h<$hp and $hp<$fence
    and [$j,$jp,$h,$hp]==[$s.job_entry_start,$s.job_value_end,$s.home_entry_start,$s.home_value_end]
    and [$jp,$hp]==[$s.job_period_at,$s.home_period_at]
    and $tape[$jp]==16 and $tape[$hp]==16 and $tape[$j-2:$j]==[1541,435]
    and $tape[$j:$jp]==$s.job and $tape[$h:$hp]==$s.home
    and decoded($tape[$j:$jp])==" "+$m.job_value and decoded($tape[$h:$hp])==" "+$m.home_value
    and $m.job_value!=$m.home_value and $first.user=="My current job is "+$m.job_value+"."
    and ($second.user|contains("I currently live in "+$m.home_value+"."));
    "copy values and independently delimited physical periods: "+$id) |
  ($second.user|split(". ")) as $chunks |
  ($chunks[0]+".") as $opening |
  (($chunks[1:-3]|join(". "))+".") as $context |
  ($chunks[-3]+".") as $repeat |
  ($chunks[-2]+".") as $terminal |
  $chunks[-1] as $question |
  ($opening|ascii_downcase|opening_roles) as $order | ($repeat|repeat_owed) as $owed |
  ($terminal|terminal_action) as $terminal_choice |
  (if ($question|endswith(" now?")) then "now"
   elif ($question|endswith(" present?")) then "present" else null end) as $ending |
  require($order!=null and $owed!=null and $terminal_choice!=null and $ending!=null
    and $ref.order==$order[0]+"_first" and $ref.owed==$owed and $ref.terminal_action==$terminal_choice
    and [$opening,$repeat,$terminal,$question,$context]
      ==[$m.opening_instruction,$m.repeat_instruction,$m.request,$m.question,$m.context]
    and $ending==$ref.ending and $ref.cube==$m.cube and $ref.repeat_wording==$m.repeat_wording
    and [$ref.order,$ref.owed,$ref.terminal_action,$ref.order_pair,$ref.repeat_pair,$ref.terminal_pair]
      ==[$m.order,$m.owed,$m.terminal_action,$m.order_pair,$m.repeat_pair,$m.terminal_pair];
    "decoded design instructions, independent roles, repeat obligation, terminal and pairs: "+$id) |
  {job:([2997]+$tape[$j-2:$jp+1]),home:([617,2097,315]+$tape[$h:$hp+1])} as $literals |
  ($order + (if $owed then ["job"] else [] end) +
    (if $terminal_choice=="home" then ["home"] else [] end)) as $roles |
  ($roles|map($literals[.])) as $sentences | (($sentences|add)+[1]) as $reply |
  require($ref.roles==$roles and [$ref.job,$ref.home]==[$literals.job,$literals.home]
    and $ref.sentences==$sentences and $ref.gold==$reply
    and $prior_ids[$id]==null and all($m.turns[]; $prior_turns[.]==null)
    and all([$m.job_value,$m.home_value][]; $prior_values[.]==null);
    "reconstructed literal gold through EOS and unique held prompts: "+$id) |
  $literals + {id:$id,order:$ref.order,owed:$owed,terminal_action:$terminal_choice,
    order_pair:$ref.order_pair,repeat_pair:$ref.repeat_pair,terminal_pair:$ref.terminal_pair,
    cube:$ref.cube,wording:$ref.wording,repeat_wording:$ref.repeat_wording,ending:$ending,roles:$roles,gold:$reply,prompt:$tape,
    bounds:{job:[$j,$jp],home:[$h,$hp]},current_user:[$current,$fence],
    prior_prompt:$first.prompt_ids,prior_reply:$first.reply_ids,turns:$m.turns,
    opening:$opening,context:$context,repeat_clause:$repeat,terminal_clause:$terminal,question:$question,
    ordinary_exact:($input.ordinary_reply==$reply and $second.stop=="eos"),
    ordinary_eos:($second.stop=="eos")}
] as $cases |
($cases|group_by(.order_pair)) as $orders |
($cases|group_by(.repeat_pair)) as $repeats |
($cases|group_by(.terminal_pair)) as $terminals |
require(all([$orders,$repeats,$terminals][]; length==$count/2 and all(.[]; .[0]!=null)) and
  all($orders[]; opposite_order) and all($repeats[]; opposite_repeat) and all($terminals[]; opposite_terminal);
  "single controlled change in every matched order, repeat and terminal pair") |
($cases|group_by(.cube)) as $cubes |
require(($cubes|length)==64 and all($cubes[]; length==8 and
  (map([.order,.owed,.terminal_action])|unique|length)==8 and
  (map({first:.turns[0],context,question,prior_prompt,prior_reply,wording,repeat_wording,bounds,
    opening:(.opening|normalized_opening)})|unique|length)==1 and
  (map(.order_pair)|unique|length)==4 and (map(.repeat_pair)|unique|length)==4 and
  (map(.terminal_pair)|unique|length)==4);
  "64 full order/repeat/terminal cubes with matched histories and source addresses") |
{count:$count,cubes:($cubes|length),order_pairs:($orders|length),repeat_pairs:($repeats|length),terminal_pairs:($terminals|length),
 ordinary_eos:($cases|map(select(.ordinary_eos))|length),ordinary_exact:($cases|map(select(.ordinary_exact))|length),
 cells:($cases|group_by([.order,.owed,.terminal_action,.wording,.repeat_wording,.ending])|map(
   {cell:(.[0]|{order,owed,terminal_action,wording,repeat_wording,ending}),rows:length})),
 cases:$cases}
