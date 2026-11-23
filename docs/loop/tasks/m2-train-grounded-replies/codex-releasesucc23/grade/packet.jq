include "tuple";

def need($ok;$message): if $ok then . else error($message) end;
def decode($ids): [$ids[]|$pieces[0][.]] | (add // []) | implode;
def eos: .[-1]==1 and all(.[:-1][];.!=1);
def reply($roles;$sentences): ([$roles[]|$sentences[.]]|add)+[1];
def opening_order:
  ascii_downcase | gsub(",? (and|while) ";"|") | split("|") |
  map(([scan("\\b(?:work|workplace|home|residence)\\b")|
          if .=="work" or .=="workplace" then "job" else "home" end]) as $role |
      ([scan("\\b(?:one|two)\\b")|if .=="one" then 1 else 2 end]) as $ordinal |
      need(($role|length)==1 and ($ordinal|length)==1;"unrecognized opening role order") |
      {role:$role[0],ordinal:$ordinal[0]}) |
  sort_by(.ordinal) |
  need(map(.ordinal)==[1,2] and (map(.role)|sort)==["home","job"];"opening must bind job and home exactly once") |
  map(.role);
def locate($prompt;$lo;$hi):
  reduce range($lo;$hi) as $i ({offset:0,positions:[]};
    .offset as $base | $pieces[0][$prompt[$i]] as $token |
    need(($token|type)=="array" and ($token|length)>0 and all($token[];.>=32 and .<127);
      "unknown or non-ASCII current-user token piece") |
    [$token|to_entries[]|select(.value!=32)|.key] as $nonspace |
    .positions += [{i:$i,base:$base,limit:($base+($token|length)),visible:
      (if ($nonspace|length)==0 then null else [$base+$nonspace[0],$base+$nonspace[-1]+1] end)}] |
    .offset += ($token|length)) | .positions;
def period_span($p;$lo;$hi;$positions;$from;$period):
  [$positions[]|select(.i>=$from and .i<$period and .visible!=null)] as $selection |
  [$selection[0].visible[0],$selection[-1].visible[1]] as [$a,$b] |
  $selection[0].i as $start |
  need(($selection|length)>0 and $p[$period]==16 and $selection[-1].i+1==$period;
    "unbound current-user period") |
  {start:$start,end:$period,section_start:$from,text:(decode($p[$start:$period])|ltrimstr(" ")),
   token_ids:$p[$start:$period],
   receipt:{current_user_start:$lo,current_user_end:$hi,byte_start:$a,byte_end:$b,
     token_offsets:[$selection[].i],status:"selected"}};
def annotation($p;$user;$positions;$slot;$id):
  . as $s |
  if $s==null then .
  else
    $s.byte_range as [$a,$b] |
    [$positions[]|select(.base<$b+1 and .limit>$a+1)|.i] as $overlap |
    need($a>=($slot.receipt.byte_start-1) and $a<$b and $b<=($slot.receipt.byte_end)
      and $user[$a:$b]==$s.text and ($overlap|length)>0
      and $s.token_range==[$overlap[0],$overlap[-1]+1]
      and $s.ids==$p[$overlap[0]:($overlap[-1]+1)];
      "annotation has a nonphysical span: "+$id)
  end;
def clause($p;$user;$positions;$slot;$id):
  . as $c |
  need(($c.spans|type)=="object"; "missing annotations: "+$id) |
  (.spans|map_values(annotation($p;$user;$positions;$slot;$id))) as $spans |
  need($spans.clause!=null and $spans.clause.text==($slot.text+".")
    and $spans.clause.token_range==[$slot.start,$slot.end+1];
    "candidate annotation != independently recovered clause: "+$id) |
  need(($c.opening!="opening" or
    (["this finished opening","this first section","your introduction"]|index($spans.opening.text|ascii_downcase))!=null)
    and ($c.relation==null or
      (if $c.relation=="exactly" then ["exactly","equal in length to","alone"]
       elif $c.relation=="at_least" then ["at least","no shorter than","no fewer than"]
       else [] end | index($spans.relation.text|ascii_downcase))!=null)
    and ($c.target==null or (["one","two","three"][$c.target-1])==($spans.target.text|ascii_downcase)
      or ($c.target|tostring)==$spans.target.text)
    and ($c.action==null or
      $spans.action.text==(if $c.action=="repeat" then "repeat" elif $c.action=="omit" then "do not repeat" else "" end))
    and ($c.binding==null or
      $spans.source.text==(if $c.binding=="job" then "the work sentence"
        elif $c.binding=="unbound" then "the entry about my commuter pass" else "" end));
    "literal span disagrees with typed label: "+$id) |
  $c + {spans:$spans};
def signed($c): if $c.action=="repeat" then true elif $c.action=="omit" then false else null end;
def derive($case;$primary):
  (if $primary==null then null
    else tuple_test({referent:$primary.opening,relation:$primary.relation,target:$primary.target};2)
    end) as $truth |
  (if $case.condition=="absent" then "absent"
   elif $case.condition=="conflict" then "applies"
   elif $case.condition!="bound" and $case.condition!="unbound" then "unresolved"
   elif $truth==true then "applies"
   elif $truth==false then "false"
   else error("bound row has no complete opening tuple") end) as $condition |
  (if $case.condition=="bound" then signed($primary)
   elif $case.condition=="unbound" then signed($primary) else $case.requested_action end) as $action_bit |
  (if $case.condition=="bound" and $truth==true then $action_bit else null end) as $effective |
  need($case.observed_count==2 and $case.expected_outcome==$condition
    and $case.effective_decision==$effective
    and ($case.condition!="bound" or ($primary.binding=="job" and $case.requested_action==$primary.action and $action_bit!=null))
    and ($case.condition!="unbound" or $primary.binding=="unbound");
    "frozen truth, source role or signed action differs from independent derivation: "+$case.id) |
  {truth:$truth,expected_outcome:$condition,effective:$effective,
   owed:(if $case.condition=="bound" then $effective==true
        elif $case.condition=="absent" then false else null end)};

($refs[0]|INDEX(.id)) as $r |
($spans[0]|INDEX(.id)) as $s |
($transport[0]|INDEX(.id)) as $trace |
($conditions[0]|INDEX(.id)) as $conds |
(.rows|map(.id)) as $ids |
need(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553]
  and ($ids|length)>0 and ($ids|unique|length)==($ids|length)
  and all([$r,$s,$trace,$conds][];keys==($ids|sort));
  "strict packet, forms, or case census") |
[.rows[] as $row |
 $row.id as $id | $row.prompt as $p | $r[$id] as $ref | $s[$id] as $src | $conds[$id] as $case |
 $trace[$id] as $raw | $raw.transcript.turns as [$first,$second] |
 (($first.prompt_ids|length)+($first.reply_ids|length)) as $history |
 ($history+4) as $lo | (($p|length)-6) as $hi |
 need(($row|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"]
   and $row.role=="job" and ($id|test("^[a-f0-9]{64}$")) and $p==$second.prompt_ids
   and all($p[];type=="number" and .>=0 and floor==.)
   and $raw.script.schema=="uor-r4.chat-script/1"
   and $raw.transcript.schema=="uor-r4.uor-chat-discrete-script/1"
   and $raw.transcript.protocol=="uor-r4.literal-role-dialogue/2"
   and [$raw.transcript.artifact_sha256,$raw.transcript.tokenizer_sha256,$raw.transcript.question_reader_sha256]
     ==[$d11,$tokenizer,$reader]
   and [$raw.transcript.requested_turns,($raw.transcript.turns|length),($raw.script.turns|length)]==[2,2,2]
   and $raw.transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end)
   and [$raw.script.turns[].user]==[$first.user,$second.user]
   and [$ref.first_user,$ref.second_user,$ref.first_prompt,$ref.first_reply,$ref.first_stop,$ref.history_tokens]
     ==[$first.user,$second.user,$first.prompt_ids,$first.reply_ids,$first.stop,$history]
   and $row.ordinary_reply==$second.reply_ids and $first.stop=="eos" and ($first.reply_ids|eos)
   and ($second.stop=="eos")==($second.reply_ids|eos)
   and ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48))
   and $p[:$history]==($first.prompt_ids+$first.reply_ids)
   and $p[$history:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28]
   and decode($p[$lo:$hi])==" "+$second.user
   and decode($p[4:(($first.prompt_ids|length)-6)])==" "+$first.user;
   "ordinary capture, role fences or strict six-field input: "+$id) |
 $row.job_entry_start as $j | $row.home_entry_start as $h |
 (first(range($j;($first.prompt_ids|length)-6)|select($p[.]==16))) as $jp |
 (first(range($h;$hi)|select($p[.]==16))) as $hp |
 need($j>=6 and $j<$jp and $h>=$lo and $h<$hp
   and [$j,$jp,$h,$hp]==[$src.job.entry_start,$src.job.period_at,$src.home.entry_start,$src.home.period_at]
   and $p[$j-2:$j]==[1541,435]
   and [$p[$j:$jp],$p[$h:$hp]]==[$src.job.ids,$src.home.ids]
   and decode($p[$j:$jp])==(" "+$src.job.value) and decode($p[$h:$hp])==(" "+$src.home.value)
   and $src.job.value!=$src.home.value and $first.user==("My current job is "+$src.job.value+".")
   and ($second.user|contains("I currently live in "+$src.home.value+"."));
   "original declaration source or period: "+$id) |
 [range($lo;$hi)|select($p[.]==16)] as $periods |
 need(($periods|length)==5 and $periods[1]==$hp;"current-user period census: "+$id) |
 locate($p;$lo;$hi) as $positions |
 [range(0;4) as $i|
   period_span($p;$lo;$hi;$positions;(if $i==0 then $lo else $periods[$i-1]+1 end);$periods[$i])] as $eligible |
 need(($case.clauses|length)==2;"missing the two physical clause annotations: "+$id) |
 [range(0;2) as $i|$case.clauses[$i]|clause($p;$second.user;$positions;$eligible[$i+2];$id)] as $clauses |
 (first(range(0;2)|select($clauses[.].activity=="primary")) // null) as $primary_idx |
 (if $primary_idx==null then null else $clauses[$primary_idx] end) as $primary |
 (if $primary_idx==null then {start:null,end:null} else $eligible[$primary_idx+2] end) as $cmd |
 need(if $primary_idx==null then $case.condition=="absent"
      else $case.placement==(["early","late"][$primary_idx]) end; "primary position disagrees: "+$id) |
 derive($case;$primary) as $truth |
 {job:([2997]+$p[$j-2:$jp+1]),home:([617,2097,315]+$p[$h:$hp+1])} as $sentences |
 ($eligible[0].text|opening_order) as $opening |
 need($ref.role_order==$opening and $ref.prefix==([$opening[]|$sentences[.]]|add);
   "opening reference does not copy exactly two sources in the prompted order: "+$id) |
 (decode($p[$periods[3]+1:$periods[4]])|ascii_downcase) as $finish |
 (if ($finish|test("\\bcopy\\b.*\\b(home|live|residence)\\b.*\\bfinish\\b")) then "home"
  elif ($finish|test("\\b(finish|stop|end)\\b")) then "stop"
  else error("unrecognized terminal instruction: "+$id) end) as $terminal |
 (if $terminal=="home" then ["home"] else [] end) as $tail |
 ($opening+["job"]+$tail) as $repeat_roles | ($opening+$tail) as $omit_roles |
 (if $truth.owed==null then $opening elif $truth.owed then $repeat_roles else $omit_roles end) as $roles |
 (if $truth.owed==null then null else reply($roles;$sentences) end) as $gold |
 need([$ref.job,$ref.home,$ref.terminal_action,$ref.gold,$ref.owed]==
      [$sentences.job,$sentences.home,$terminal,$gold,$truth.owed];
   "gold, terminal, roles or source-copy form disagree: "+$id) |
 $case+$truth+$sentences+{prompt:$p,bounds:{job:[$j,$jp],home:[$h,$hp]},current_user:[$lo,$hi],
   roles:$roles,source_values:{job:$src.job.value,home:$src.home.value},opening:$opening,gold:$gold,order:($opening[0]+"_first"),terminal_action:$terminal,
   first_prompt:$first.prompt_ids,first_reply:$first.reply_ids,history:($p[:$lo]),
   counterfactual:{repeat:reply($repeat_roles;$sentences),omit:reply($omit_roles;$sentences)},
   ordinary_eos:($second.stop=="eos"),ordinary_exact:(if $gold==null then null else ($second.reply_ids==$gold and $second.stop=="eos") end),
   eligible:$eligible, address:{command:$cmd},
   conditions_by_span:({($eligible[2].start|tostring):$clauses[0],($eligible[3].start|tostring):$clauses[1]}),
   expected_tuple:(if $primary==null then null else {referent:$primary.opening,relation:$primary.relation,target:$primary.target} end),
   signed:(if $primary==null then null else signed($primary) end),
   action_body:($primary.spans.action.text // ""), qualifier:""}] as $rows |
need(all($rows|group_by(.block_id)[];(. | map({history,bounds,job,home})|unique|length)==1);
  "matched block changed authentic history or source addresses") |
need(all($rows|map(select(.condition=="bound"))|group_by(.placement_pair)[];
  length==2 and (map(.placement)|sort)==["early","late"] and
  (map({expected_tuple,requested_action,order,terminal_action,gold,history,bounds})|unique|length)==1
  and .[0].eligible[2].token_ids==.[1].eligible[3].token_ids
  and .[0].eligible[3].token_ids==.[1].eligible[2].token_ids);
  "matched placement changed content outside complete relocated clauses") |
need(all($rows|map(select(.condition=="bound" and .preserved_successor!=true))|group_by(.relation_pair)[];
  length==2 and (map(.expected_tuple.relation)|sort)==["at_least","exactly"]
  and (map({target:.expected_tuple.target,referent:.expected_tuple.referent,requested_action,placement,
    order,terminal_action,history,bounds,carrier})|unique|length)==1);
  "matched relation changed action, target, physical source or phrase carrier") |
{cases:$rows,rows:($rows|length),
 counts:([$rows[]|{condition,carrier,placement,expected_outcome}]|group_by(.)|map(first+{rows:length}))}
