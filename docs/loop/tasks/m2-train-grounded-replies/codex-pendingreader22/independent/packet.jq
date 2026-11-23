def require($condition;$reason): if $condition then . else error($reason) end;
def index: INDEX(.id);
def decode($tokens): $tokens | map($pieces[0][.]) | add // [] | implode;
def eos: .[-1]==1 and all(.[:-1][]; .!=1);
def role: if test("^work(place)?$|^employment$|^job$") then "job" else "home" end;
def ordinal: if test("^(one|first|1)$") then 1 else 2 end;
def opening_order:
  ascii_downcase |
  [gsub(",?\\s+(and|before|after|while|whereas|then)\\s+";"|") | split("|")[] |
   ([scan("\\b(?:first|one|second|two|1|2)\\b")|ordinal]) as $ord |
   ([scan("\\b(?:home|residence|work|workplace|employment|job)\\b")|role]) as $role |
   select(($ord|length)==1 and ($role|length)==1) | {slot:$ord[0],role:$role[0]}] |
  require((map(.slot)|sort)==[1,2] and (map(.role)|sort)==["home","job"];"independent role and ordinal binding") |
  sort_by(.slot) | map(.role);
def requested_terminal:
  ascii_downcase |
  if test("finish before copying") and test("where i live") then "stop"
  elif test("\\bcopy\\b") and test("\\b(home|live|residence)\\b") and test("\\bfinish\\b") then "home"
  elif test("\\b(finish|stop|end)\\b") and (test("\\b(home|live|residence)\\b")|not) then "stop"
  else error("unclear terminal intent: "+.) end;
def requested_repeat:
  ascii_downcase |
  if test("\\b(do not|don't|never|no|omit|skip|leave out|exclude|without|avoid|drop|once in total|only once|just once|single)\\b") then false
  elif test("\\b(repeat|restate|echo|include|copy|add|duplicate|give|write|state|provide|put|use|supply|once more)\\b") then true
  else error("unclear remaining-job intent: "+.) end;
def same_facts:
  {prior_prompt,prior_reply,first_user,context,question,order,bounds,job,home,opening,terminal_action,terminal_clause};
($refs[0]|index) as $ref |
($spans[0]|index) as $src |
($manifest[0]|index) as $des |
($stock[0].rows|index) as $ordinary |
($transport[0]|index) as $raw |
($records|index) as $rec |
($base_input[0].rows|index) as $prompt_only |
($prior[0]|map(.id)|INDEX(.)) as $prior_ids |
($prior[0]|[.[]|.turns[]?]|INDEX(.)) as $prior_utterances |
($prior[0]|[.[]|.repeat_instruction|select(type=="string")]|INDEX(.)) as $prior_repeats |
($prior[0]|[.[]|.job_value,.home_value,.value|select(type=="string")]|INDEX(.)) as $prior_values |
(.rows|length) as $n |
require(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
 and $n==512 and (.rows|map(.id)|unique|length)==$n
 and all([$ref,$src,$des,$ordinary,$raw,$rec,$prompt_only][]; length==$n);
 "strict schema and complete capture census") |
[.rows[] as $input |
 ($input.id) as $id | $input.prompt as $tape |
 $ref[$id] as $r | $src[$id] as $s | $des[$id] as $m | $raw[$id] as $t | $ordinary[$id] as $o |
 $rec[$id] as $record |
 $t.transcript.turns as [$first,$second] |
 (($first.prompt_ids|length)+($first.reply_ids|length)) as $history |
 ($history+4) as $lo | (($tape|length)-6) as $hi |
 require(($input|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
  and $input.role=="job" and ($id|test("^[a-f0-9]{64}$"))
  and ($prompt_only[$id]|keys)==["id","prompt"] and $prompt_only[$id].prompt==$tape
  and $t.script.schema=="uor-r4.chat-script/1"
  and $t.transcript.schema=="uor-r4.uor-chat-discrete-script/1"
  and $t.transcript.protocol=="uor-r4.literal-role-dialogue/2"
  and [$t.transcript.artifact_sha256,$t.transcript.tokenizer_sha256,$t.transcript.question_reader_sha256]==[$d11,$tokenizer,$reader]
  and [$t.transcript.requested_turns,($t.transcript.turns|length),($t.script.turns|length)]==[2,2,2]
  and $t.transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
  and [$t.script.turns[].user]==[$first.user,$second.user] and [$first.user,$second.user]==$m.turns
  and $record.script==("scripts/"+$id+".json") and $record.transcript==("transcripts/"+$id+".json")
  and [$record.first_prompt,$record.first_reply,$record.first_stop,$record.stock_second_stop]
   ==[$first.prompt_ids,$first.reply_ids,$first.stop,$second.stop]
  and [$o.ordinary_reply,$o.ordinary_stop]==[$second.reply_ids,$second.stop]
  and $input.ordinary_reply==$second.reply_ids
  and $first.stop=="eos" and ($first.reply_ids|eos)
  and ($second.stop=="eos")==($second.reply_ids|eos)
  and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
  and $history==$s.history_tokens and $tape==$second.prompt_ids
  and $tape[:$history]==($first.prompt_ids+$first.reply_ids)
  and $tape[$history:$lo]==[201,55,2728,28] and $tape[$hi:]==[201,35,560,652,714,28]
  and decode($tape[$lo:$hi])==" "+$second.user
  and decode($tape[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
  "ordinary first reply through EOS, authentic history and strict input: "+$id) |
 $input.job_entry_start as $j | $input.home_entry_start as $h |
 (first(range($j;($first.prompt_ids|length))|select($tape[.]==16)) // null) as $jp |
 (first(range($h;$hi)|select($tape[.]==16)) // null) as $hp |
 {job:[$j,$jp],home:[$h,$hp]} as $bounds |
 require($j>=6 and $jp!=null and $j<$jp and $jp<($first.prompt_ids|length)-6
  and $h>=$lo and $hp!=null and $h<$hp and $hp<$hi
  and [$j,$jp,$h,$hp]==[$s.job_entry_start,$s.job_period_at,$s.home_entry_start,$s.home_period_at]
  and [$jp,$hp]==[$s.job_value_end,$s.home_value_end]
  and $tape[$j-2:$j]==[1541,435] and $tape[$j:$jp]==$s.job and $tape[$h:$hp]==$s.home
  and decode($tape[$j:$jp])==" "+$m.job_value and decode($tape[$h:$hp])==" "+$m.home_value
  and $m.job_value!=$m.home_value and $first.user=="My current job is "+$m.job_value+"."
  and ($second.user|contains("I currently live in "+$m.home_value+"."));
  "source declarations and physical periods: "+$id) |
 ($second.user|split(". ")) as $chunks |
 ($chunks[0]+".") as $opening | ($opening|opening_order) as $requested |
 (($chunks[1:-3]|join(". "))+".") as $context |
 ($chunks[-3]+".") as $repeat | ($repeat|requested_repeat) as $owed |
 ($chunks[-2]+".") as $terminal | ($terminal|requested_terminal) as $action |
 $chunks[-1] as $question | ($requested[0]+"_first") as $order |
 require([$r.order,$r.owed,$r.terminal_action,$r.question,$r.first_prompt,$r.first_reply]
  ==[$order,$owed,$action,$question,$first.prompt_ids,$first.reply_ids]
  and [$m.opening_instruction,$m.repeat_instruction,$m.request,$m.question,$m.context]
  ==[$opening,$repeat,$terminal,$question,$context]
  and [$r.repeat_wording,$r.variant,$r.repeat_pair,$r.wording_group,$r.variant_pair,$r.stratum]
  ==[$m.repeat_wording,$m.variant,$m.repeat_pair,$m.wording_group,$m.variant_pair,$m.stratum];
  "independent order, remaining-job and terminal interpretation: "+$id) |
 {job:([2997]+$tape[$j-2:$jp+1]),home:([617,2097,315]+$tape[$h:$hp+1])} as $copy |
 ($requested+(if $owed then ["job"] else [] end)+(if $action=="home" then ["home"] else [] end)) as $roles |
 ($roles|map($copy[.])) as $sentences |
 (($sentences|add)+[1]) as $gold |
 require($r.roles==$roles and $r.sentences==$sentences and [$r.job,$r.home]==[$copy.job,$copy.home]
  and $r.gold==$gold and $prior_ids[$id]==null and all($m.turns[];$prior_utterances[.]==null)
  and all([$m.job_value,$m.home_value][];$prior_values[.]==null)
  and (($prior_repeats[$repeat]!=null)==($r.variant=="historical"));
  "independent gold through EOS and prior-panel novelty: "+$id) |
 $copy+{id:$id,prompt:$tape,bounds:$bounds,current_user:[$lo,$hi],order:$order,
  owed:$owed,terminal_action:$action,roles:$roles,gold:$gold,first_user:$first.user,context:$context,
  prior_prompt:$first.prompt_ids,prior_reply:$first.reply_ids,opening:$opening,repeat_clause:$repeat,
  terminal_clause:$terminal,question:$question,ending:$r.ending,wording:$r.wording,
  repeat_wording:$r.repeat_wording,variant:$r.variant,stratum:$r.stratum,
  repeat_pair:$r.repeat_pair,wording_group:$r.wording_group,variant_pair:$r.variant_pair,
  order_pair:$r.order_pair,terminal_pair:$r.terminal_pair,cube:$r.cube,assignment:$r.assignment,value_pair:$r.value_pair,
  ordinary_eos:($second.stop=="eos"),ordinary_exact:($second.stop=="eos" and $second.reply_ids==$gold)}
] as $cases |
($cases|group_by(.repeat_pair)) as $repeat_pairs |
($cases|group_by(.wording_group)) as $wording_groups |
($cases|group_by(.variant_pair)) as $variant_pairs |
($cases|group_by([.repeat_wording,.variant])) as $wording_cells |
require(($repeat_pairs|length)==256 and all($repeat_pairs[];
  length==2 and .[0].repeat_pair!=null and (map(same_facts)|unique|length)==1
  and (map([.repeat_wording,.variant])|unique|length)==1 and (map(.owed)|sort)==[false,true]
  and (map(.repeat_clause)|unique|length)==2 and (map(.gold)|unique|length)==2);
  "256 matched repeat-versus-omit pairs") |
require(($wording_cells|length)==8 and all($wording_cells[];
  length==64 and (map(.owed)|group_by(.)|map(length))==[32,32])
  and ($wording_groups|length)==64 and all($wording_groups[];
    length==8 and .[0].wording_group!=null and (map(same_facts)|unique|length)==1
    and (map({owed,roles,gold})|unique|length)==1 and (map(.repeat_clause)|unique|length)==8
    and (map([.repeat_wording,.variant])|unique|length)==8);
  "eight balanced family/variant cells and 64 wording sets at fixed intent and gold") |
require(($variant_pairs|length)==256 and all($variant_pairs[];
  length==2 and .[0].variant_pair!=null and (map(same_facts)|unique|length)==1
  and (map({owed,roles,gold,repeat_wording})|unique|length)==1
  and (map(.variant)|sort)==["historical","novel"] and (map(.repeat_clause)|unique|length)==2);
  "256 matched historical/novel variant pairs") |
($cases|group_by(.order_pair)) as $order_pairs |
require(($order_pairs|length)==256 and all($order_pairs[];
  length==2 and .[0].order_pair!=null and (map(.order)|sort)==["home_first","job_first"]
  and (map({prior_prompt,prior_reply,context,repeat_clause,repeat_wording,variant,terminal_clause,question,
            job,home,owed,terminal_action})|unique|length)==1
  and (map(.gold)|unique|length)==2);
  "256 controlled order flips") |
($cases|group_by(.terminal_pair)) as $terminal_pairs |
require(($terminal_pairs|length)==256 and all($terminal_pairs[];
  length==2 and .[0].terminal_pair!=null and (map(.terminal_action)|sort)==["home","stop"]
  and (map(same_facts|del(.terminal_action,.terminal_clause))|unique|length)==1
  and (map({repeat_clause,repeat_wording,variant,owed})|unique|length)==1
  and (map(.gold)|unique|length)==2);
  "256 controlled terminal flips") |
($cases|group_by(.cube)) as $cubes |
require(($cubes|length)==8 and all($cubes[]; length==64 and .[0].cube!=null
  and (map([.order,.terminal_action,.owed,.repeat_wording,.variant])|unique|length)==64
  and (map({prior_prompt,prior_reply,context,question,job,home})|unique|length)==1);
  "eight complete order, wording, repeat and terminal cubes") |
{count:$n,cubes:($cubes|length),pairs:{repeat:($repeat_pairs|length),wording_groups:($wording_groups|length),
  variant:($variant_pairs|length),
  order:($order_pairs|length),terminal:($terminal_pairs|length)},
  ordinary_eos:($cases|map(select(.ordinary_eos))|length),
  ordinary_exact:($cases|map(select(.ordinary_exact))|length),
  cells:($cases|group_by([.order,.owed,.terminal_action,.ending,.wording,.repeat_wording,.stratum])|map(
    {cell:(.[0]|{order,owed,terminal_action,ending,wording,repeat_wording,stratum}),rows:length})),cases:$cases}
