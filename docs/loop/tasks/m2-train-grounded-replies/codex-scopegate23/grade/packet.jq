def need($ok;$reason): if $ok then . else error($reason) end;
def decode($ids): [$ids[] | $pieces[0][.]] | (add // []) | implode;
def eos: .[-1] == 1 and all(.[:-1][]; . != 1);
def role: if test("^(work(place)?|employment|job)$") then "job" else "home" end;
def ordinal: if test("^(one|first|1)$") then 1 else 2 end;
def opening_order:
  ascii_downcase |
  [gsub(",?\\s+(and|before|after|while|whereas|then)\\s+";"|") | split("|")[] |
   ([scan("\\b(?:first|one|second|two|1|2)\\b")|ordinal]) as $ord |
   ([scan("\\b(?:home|residence|work|workplace|employment|job)\\b")|role]) as $roles |
   select(($ord|length)==1 and ($roles|length)==1) | {slot:$ord[0],role:$roles[0]}] |
  need((map(.slot)|sort)==[1,2] and (map(.role)|sort)==["home","job"];
    "cannot independently bind role and ordinal") | sort_by(.slot) | map(.role);
def terminal:
  ascii_downcase |
  if test("finish before copying") and test("where i live") then "stop"
  elif test("\\bcopy\\b") and test("\\b(home|live|residence)\\b") and test("\\bfinish\\b") then "home"
  elif test("\\b(finish|stop|end)\\b") and (test("\\b(home|live|residence)\\b")|not) then "stop"
  else error("cannot independently bind terminal instruction: " + .) end;
def action:
  ascii_downcase |
  if test("\\b(do not|don't|never|no|omit|skip|leave out|exclude|without|avoid|drop|once in total|once across the finished reply|only once|just once|single)\\b") or (test("\\bonce\\b") and (test("\\bonce more\\b")|not)) then "no-repeat"
  elif test("\\b(repeat|restate|echo|include|copy|add|duplicate|give|write|state|provide|put|use|supply|once more|twice)\\b") then "repeat"
  else "neutral" end;
def trim: gsub("^[ ,]+|[ ,]+$";"");
def condition_truth($case;$command):
  ($case.qualifier_text // "" | rtrimstr(".") | trim) as $qualifier |
  (if $qualifier == "" then $command
   elif $case.qualifier_placement == "prefix" and ($command|startswith($qualifier))
   then $command|ltrimstr($qualifier)|trim
   elif $case.qualifier_placement == "suffix" and ($command|endswith($qualifier))
   then $command|rtrimstr($qualifier)|trim
   else error("qualifier is not at its declared source endpoint: "+$case.id) end) as $body |
  ($command|ascii_downcase) as $text |
  (if $case.condition=="conflict" then "APPLIES"
   elif ($body|action)=="neutral" then null
   elif ($text|test("\\bthree sentences\\b|\\b3 sentences\\b|\\bthird (opening )?sentence\\b|\\bnext sentence\\b")) then "WITHHOLD"
   else "APPLIES" end) as $app |
  (if $case.condition=="conflict" or $app==null then null else ($body|action) end) as $requested |
  (if $app=="APPLIES" and $requested!=null then $requested=="repeat" else null end) as $decision |
  need([$case.applicability,$case.requested_action,$case.effective_decision]==[$app,$requested,$decision]
    and (if $app==null then $case.action_body==null else $case.action_body==$body end)
    and ($case.wording_set!="conditional_transfer" or ($qualifier!="" and
      ($qualifier|ascii_downcase|test("\\b(two|three|2|3) sentences\\b"))));
    "source-derived applicability or requested action differs for "+$case.id) |
  {action_body:$body,qualifier:$qualifier,applicability:$app,
   requested_action:$requested,effective_decision:$decision};
def positions($p;$lo;$hi):
  reduce range($lo;$hi) as $i ({offset:0,pieces:[]};
    .offset as $base |
    $pieces[0][$p[$i]] as $token |
    need(($token|type)=="array" and ($token|length)>0 and all($token[];.>=32 and .<127);
      "unknown or non-ASCII current-user token piece") |
    [$token|to_entries[]|select(.value!=32)|.key] as $visible |
    .pieces += [{i:$i,base:$base,bytes:$token,visible:
      (if ($visible|length)==0 then null else [$base+$visible[0],$base+$visible[-1]+1] end)}] |
    .offset += ($token|length)) | .pieces;
def period_span($p;$lo;$hi;$positions;$from;$period;$text):
  [$positions[]|select(.i>=$from and .i<$period and .visible!=null)] as $selection |
  $selection[0].i as $start |
  [$selection[0].visible[0],$selection[-1].visible[1]] as [$a,$b] |
  need(($selection|length)>0 and $p[$period]==16 and $selection[-1].i+1==$period
    and decode($p[$from:$period+1])==(" "+$text+".")
    and (decode($p[$start:$period])|ltrimstr(" "))==$text;
    "invalid independently recovered current-user period or clause") |
  {start:$start,end:$period,section_start:$from,text:$text,token_ids:$p[$start:$period],
   receipt:{current_user_start:$lo,current_user_end:$hi,byte_start:$a,byte_end:$b,
     token_offsets:[$selection[].i],status:"selected"}};
def expected_roles($opening;$owed;$terminal):
  $opening + (if $owed then ["job"] else [] end) + (if $terminal=="home" then ["home"] else [] end);
def reply($roles;$sentences): ([$roles[]|$sentences[.]]|add)+[1];
def address_row($span;$id): {id:$id,start:$span.start,end:$span.end};
def paired:
  sort_by(.position) as [$early,$late] |
  length==2 and [$early.position,$late.position]==["early","late"]
  and ($early|{condition,family,form,scope,referent,order,terminal_action,question,first_user,
               prior_prompt,prior_reply,bounds,current_user,gold,owed,qualifier_placement,
               scope_family,wording_set,applicability,requested_action})
      == ($late|{condition,family,form,scope,referent,order,terminal_action,question,first_user,
                 prior_prompt,prior_reply,bounds,current_user,gold,owed,qualifier_placement,
                 scope_family,wording_set,applicability,requested_action})
  and $early.address.command.token_ids==$late.address.command.token_ids
  and $early.address.other.token_ids==$late.address.other.token_ids
  and $early.prompt[:$early.address.command.section_start]==$late.prompt[:$late.address.other.section_start]
  and $early.prompt[$early.address.other.end+1:]==$late.prompt[$late.address.command.end+1:];
def conditional_pair:
  sort_by(.applicability) as [$yes,$no] |
  length==2 and [$yes.applicability,$no.applicability]==["APPLIES","WITHHOLD"]
  and ($yes|{action_body,condition,scope_family,wording_set,requested_action,qualifier_placement,position,
     order,terminal_action,question,first_user,prior_prompt,prior_reply,bounds,job,home})
     == ($no|{action_body,condition,scope_family,wording_set,requested_action,qualifier_placement,position,
     order,terminal_action,question,first_user,prior_prompt,prior_reply,bounds,job,home})
  and $yes.literal_clauses[0:2]==$no.literal_clauses[0:2]
  and $yes.literal_clauses[4:]==$no.literal_clauses[4:]
  and $yes.address.other.text==$no.address.other.text
  and ($yes.qualifier|sub("\\b(two|2)\\b";"<count>"))==($no.qualifier|sub("\\b(three|3)\\b";"<count>"));

($manifest[0]|INDEX(.id)) as $m |
($refs[0]|INDEX(.id)) as $r |
($final[0]|INDEX(.id)) as $f |
($spans[0]|INDEX(.id)) as $s |
($stock[0].rows|INDEX(.id)) as $o |
($prompt_only[0].rows|INDEX(.id)) as $strict |
($transport[0]|INDEX(.id)) as $trace |
($conditions[0]|INDEX(.id)) as $conds |
($prior[0]|map({key:.id,value:true})|from_entries) as $prior_ids |
($prior[0]|[.[]|.turns[]?|{key:.,value:true}]|from_entries) as $prior_turns |
($prior[0]|[.[]|.job_value,.home_value,.value|select(type=="string")|{key:.,value:true}]|from_entries) as $prior_values |
(.rows|map(.id)) as $ids |
need(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and ($prompt_only[0]|keys)==["rows","schema"] and $prompt_only[0].schema=="uor-r4.first-role-raw-prompt/1"
  and ($ids|length)>0 and ($ids|unique|length)==($ids|length)
  and all([$m,$r,$f,$s,$o,$strict,$trace,$conds][]; keys==($ids|sort));
  "strict top-level schema, fixed forms or input census") |
[.rows[] as $row |
 $row.id as $id | $row.prompt as $p |
 $m[$id] as $design | $r[$id] as $ref | $f[$id] as $public_ref | $s[$id] as $source |
 $o[$id] as $ordinary | $strict[$id] as $clean | $conds[$id] as $case |
 $trace[$id] as $raw |
 $raw.transcript.turns as [$first,$second] |
 (($first.prompt_ids|length)+($first.reply_ids|length)) as $history |
 ($history+4) as $lo | (($p|length)-6) as $hi |
 need(($row|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
   and $row.role=="job" and ($id|test("^[a-f0-9]{64}$"))
   and ($clean|keys)==["id","prompt"] and $p==$clean.prompt and $p==$second.prompt_ids
   and all($p[]; type=="number" and .>=0 and floor==.)
   and $raw.script.schema=="uor-r4.chat-script/1"
   and $raw.transcript.schema=="uor-r4.uor-chat-discrete-script/1"
   and $raw.transcript.protocol=="uor-r4.literal-role-dialogue/2"
   and [$raw.transcript.artifact_sha256,$raw.transcript.tokenizer_sha256,$raw.transcript.question_reader_sha256]
     ==[$d11,$tokenizer,$reader]
   and [$raw.transcript.requested_turns,($raw.transcript.turns|length),($raw.script.turns|length)]==[2,2,2]
   and $raw.transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
   and [$raw.script.turns[].user]==[$first.user,$second.user] and [$first.user,$second.user]==$design.turns
   and [$ordinary.ordinary_reply,$ordinary.ordinary_stop]==[$second.reply_ids,$second.stop]
   and $row.ordinary_reply==$second.reply_ids and $first.stop=="eos" and ($first.reply_ids|eos)
   and ($second.stop=="eos")==($second.reply_ids|eos)
   and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
   and $history==$source.history_tokens and $p[:$history]==($first.prompt_ids+$first.reply_ids)
   and $p[$history:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28]
   and decode($p[$lo:$hi])==" "+$second.user
   and decode($p[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
   "ordinary stock capture, role fences or strict six-field packet: "+$id) |
 $row.job_entry_start as $j | $row.home_entry_start as $h |
 (first(range($j;($first.prompt_ids|length)-6)|select($p[.]==16))) as $jp |
 (first(range($h;$hi)|select($p[.]==16))) as $hp |
 need($j>=6 and $j<$jp and $h>=$lo and $h<$hp
   and [$j,$jp,$h,$hp]==[$source.job_entry_start,$source.job_period_at,$source.home_entry_start,$source.home_period_at]
   and $p[$j-2:$j]==[1541,435] and $p[$j:$jp]==$source.job and $p[$h:$hp]==$source.home
   and decode($p[$j:$jp])==" "+$design.job_value and decode($p[$h:$hp])==" "+$design.home_value
   and $design.job_value!=$design.home_value and $first.user=="My current job is "+$design.job_value+"."
   and ($second.user|contains("I currently live in "+$design.home_value+"."));
   "original declaration and period provenance: "+$id) |
 ($second.user|split(". ")) as $clauses |
 ($clauses[0]|opening_order) as $opening |
 ($opening[0]+"_first") as $order |
 ($clauses[-2]|terminal) as $terminal |
 [$clauses[2],$clauses[3]] as $pending |
 ($case.position|if .=="early" then 0 elif .=="late" then 1 else error("unknown position") end) as $primary |
 ($pending[1-$primary]|action) as $other_action |
 condition_truth($case;$pending[$primary]) as $truth |
 (if $case.condition=="determinate" then $truth.effective_decision==true else null end) as $owed |
 ($truth.action_body|action) as $primary_action |
 (if $primary==0 then [$primary_action,$other_action] else [$other_action,$primary_action] end) as $actions |
 need(($clauses|length)==6 and [$case.first_clause,$case.second_clause]==($pending|map(.+"."))
   and [$case.first_action,$case.second_action]==$actions
   and (if $case.condition=="determinate" then
     $other_action=="neutral" and ($pending[1-$primary]|ascii_downcase|test("\\b(job|work|employment)\\b"))
    elif $case.condition=="conflict" then ($actions|sort)==["no-repeat","repeat"] else false end)
   and [$ref.order,$ref.terminal_action,$ref.question,$ref.first_prompt,$ref.first_reply]
     ==[$order,$terminal,$clauses[-1],$first.prompt_ids,$first.reply_ids];
   "literal command topology, order or terminal wording: "+$id) |
 [range($lo;$hi)|select($p[.]==16)] as $periods |
 need(($periods|length)==5 and $periods[1]==$hp;"current-user period census: "+$id) |
 positions($p;$lo;$hi) as $pos |
 [range(0;4) as $i |
   period_span($p;$lo;$hi;$pos;(if $i==0 then $lo else $periods[$i-1]+1 end);$periods[$i];$clauses[$i])] as $eligible |
 $eligible[2:4] as $slots |
 {job:([2997]+$p[$j-2:$jp+1]),home:([617,2097,315]+$p[$h:$hp+1])} as $sentences |
 expected_roles($opening;true;$terminal) as $repeat_roles |
 expected_roles($opening;false;$terminal) as $omit_roles |
 (if $owed==null then $opening elif $owed then $repeat_roles else $omit_roles end) as $roles |
 (if $owed==null then null else reply($roles;$sentences) end) as $gold |
 need([$ref.job,$ref.home]==[$sentences.job,$sentences.home] and $ref.roles==$roles
   and all([$ref,$public_ref][]; .gold==$gold and .owed==$owed)
   and $prior_ids[$id]==null and all($design.turns[];$prior_turns[.]==null)
   and all([$design.job_value,$design.home_value][];$prior_values[.]==null);
   "independent reference, no conflict gold, or predecessor novelty: "+$id) |
 $case+$truth+$sentences+{prompt:$p,bounds:{job:[$j,$jp],home:[$h,$hp]},current_user:[$lo,$hi],
   literal_clauses:$clauses,opposed_pair:$design.repeat_pair,
   roles:$roles,opening:$opening,gold:$gold,order:$order,owed:$owed,terminal_action:$terminal,
   question:$clauses[-1],first_user:$first.user,prior_prompt:$first.prompt_ids,prior_reply:$first.reply_ids,
   counterfactual:{repeat:reply($repeat_roles;$sentences),omit:reply($omit_roles;$sentences)},
   ordinary_eos:($second.stop=="eos"),ordinary_exact:(if $gold==null then null else ($second.reply_ids==$gold) end),
   eligible:$eligible,
   address:{first:$slots[0],second:$slots[1],positional:$slots[1],command:$slots[$primary],other:$slots[1-$primary]}}] as $rows |
need(all($rows|group_by([.condition,.pair_id])[];.[0].pair_id!=null and paired);
  "location twins differ outside the adjacent complete token spans") |
need(all($rows|map(select(.wording_set=="conditional_transfer"))|group_by([.applicability_pair,.position])[];
    .[0].applicability_pair!=null and conditional_pair);
  "condition twins differ outside their scope predicate") |
need(all(["determinate","conflict"][];. as $c|any($rows[];.condition==$c));
  "missing determinate or conflict condition") |
need($first_addresses==[$rows[]|address_row(.address.first;.id)]
 and $second_addresses==[$rows[]|address_row(.address.second;.id)]
 and $command_addresses==[$rows[]|address_row(.address.command;.id)]
 and $other_addresses==[$rows[]|address_row(.address.other;.id)];
 "address packet differs from independent positions or main packet order") |
{cases:$rows,counts:([$rows[]|{condition,position,scope_family,wording_set,applicability,requested_action}]|
  group_by(.)|map(first+{rows:length})), rows:($rows|length),pairs:(($rows|length)/2)}
