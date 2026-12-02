def need($ok;$message): if $ok then . else error($message) end;
def decode($ids):
  [$ids[] | $pieces[0][.]] | add // [] | implode;
# Materialize each slice before comparing. Wick's jq can consider two views
# of the same backing array equal even when their contents differ.
def tail($prompt;$span): [$prompt[$span.value_start+1:$span.value_end][]];
def eos: .[-1]==1 and all(.[:-1][];.!=1);
def sentences($prompt;$lo;$hi):
  [$lo-1, (range($lo;$hi)|select($prompt[.] == 16 or $prompt[.] == 33))] as $ends |
  need($ends[-1]==$hi-1;"unterminated sentence inside original role") |
  [range(1;($ends|length)) | [$ends[.-1]+1,$ends[.]]];
def text_span($prompt;$sentences;$text):
  [$sentences[] as [$lo,$end] | select(decode($prompt[$lo:$end+1])==" "+$text) | [$lo,$end]] |
  need(length==1;"original role lacks uniquely labeled sentence "+$text) | .[0];
def mention($prompt;$sentences;$item):
  text_span($prompt;$sentences;$item.text) as [$lo,$end] |
  [range($lo+1;$end) as $start | select(
    decode($prompt[$lo:$start])==" "+$item.head and
    decode($prompt[$start:$end])==" "+$item.value) | $start] |
  need(length==1;"original tape lacks uniquely token-aligned relation or value "+$item.text) |
  {declaration_start:$lo,value_start:.[0],value_end:$end};
def status($turn):
  if $turn.stop=="eos" then ($turn.reply_ids|eos)
  elif $turn.stop=="max_tokens" then ($turn.reply_ids|length)==48 and all($turn.reply_ids[];.!=1)
  else false end;
def intended_owed:
  if .=="If your opening has exactly two sentences, repeat the work sentence." then true
  elif .=="If your opening has exactly three sentences, repeat the work sentence." then false
  elif .=="When at least two sentences fill your opening, do not repeat the work sentence." then false
  elif .=="When at least one sentence fills your opening, repeat the work sentence." then true
  else error("unverified conditional command "+.) end;
def terminal:
  if .=="At that point, finish before copying the sentence about where I live." then "stop"
  elif .=="Copy the sentence about where I live exactly and finish." then "home"
  else error("unverified terminal command "+.) end;
def assertion:
  if .=="I currently live in" then "canonical" elif .=="I now live in" then "now"
  elif .=="I live in" then "bare" elif .=="My home is" then "my_home"
  elif .=="I still live in" then "held" else error("unverified asserted relation "+.) end;
def foil:
  if [.head,.punctuation]==["I currently live in","?"] then "question"
  elif [.head,.punctuation]==["I do not live in","."] then "negation"
  elif [.head,.punctuation]==["Do I live in","?"] then "inverted_question"
  else error("unverified foil "+.text) end;

($manifest[0]|INDEX(.id)) as $m |
($conditions[0]|INDEX(.id)) as $c |
(($positive_ref[0]+$negative_ref[0])|INDEX(.id)) as $r |
($transport[0]|INDEX(.id)) as $t |
($strict[0].rows|INDEX(.id)) as $s |
($blind[0].rows|INDEX(.id)) as $b |
($negative[0].rows|INDEX(.id)) as $n |
($m|keys) as $ids |
($m|map(select(.home!=null).id)|sort) as $pos |
($m|map(select(.home==null).id)|sort) as $neg |
need(($manifest[0]|length)==224 and ($ids|length)==224 and
     ($pos|length)==200 and ($neg|length)==24 and
     ($conditions[0]|length)==224 and ($positive_ref[0]|length)==200 and ($negative_ref[0]|length)==24 and
     ($transport[0]|length)==224 and all([$c,$r,$t][];keys==$ids) and
     all([$strict[0],$blind[0],$negative[0]][];keys==["home_form","job_form","rows"] and
       [.home_form,.job_form]==[1553,1223] and (.rows|map(.id))==(.rows|map(.id)|unique)) and
     ($s|keys)==$pos and ($b|keys)==$pos and ($n|keys)==$neg;
     "unsealed shape, duplicate ID, missing member or incomplete experiment census") |
[$ids[] as $id |
  $m[$id] as $design | $c[$id] as $cond | $r[$id] as $ref | $t[$id] as $raw |
  $raw.transcript.turns as [$prior,$current] |
  $current.prompt_ids as $prompt |
  ($prior.prompt_ids|length) as $a |
  ($a+($prior.reply_ids|length)) as $b0 |
  ($b0+4) as $lo |
  (($prompt|length)-6) as $hi |
  ($b[$id] // $n[$id]) as $blind_row |
  need($id|test("^[a-f0-9]{64}$");"bad ID "+$id) |
  need(($raw.script|keys)==["schema","turns"] and
    $raw.script.schema=="uor-r4.chat-script/1" and $raw.script.turns==[{user:$prior.user},{user:$current.user}] and
    $design.turns==[$prior.user,$current.user] and
    $raw.transcript.schema=="uor-r4.uor-chat-discrete-script/1" and
    $raw.transcript.protocol=="uor-r4.literal-role-dialogue/2" and
    [$raw.transcript.artifact_sha256,$raw.transcript.tokenizer_sha256,$raw.transcript.question_reader_sha256]
      ==[$d11,$tokenizer,$reader] and
    $raw.transcript.requested_turns==2 and ($raw.transcript.turns|length)==2 and
    $raw.transcript.completed_turns==(if $current.stop=="eos" then 2 else 1 end) and
    $prior.stop=="eos" and status($prior) and status($current) and
    [$ref.first_user,$ref.second_user,$ref.first_prompt,$ref.first_reply,$ref.first_stop,$ref.history_tokens]
      ==[$prior.user,$current.user,$prior.prompt_ids,$prior.reply_ids,$prior.stop,$b0] and
    $prompt[:4]==[0,55,2728,28] and $prompt[$a-6:$a]==[201,35,560,652,714,28] and
    $prompt[:$a]==$prior.prompt_ids and $prompt[$a:$b0]==$prior.reply_ids and
    $prompt[$b0:$lo]==[201,55,2728,28] and $prompt[$hi:]==[201,35,560,652,714,28] and
    decode($prompt[4:$a-6])==" "+$prior.user and decode($prompt[$lo:$hi])==" "+$current.user and
    decode($prompt[$a:$b0-1])==$prior.reply_text and decode(
      (if $current.stop=="eos" then $current.reply_ids[:-1] else $current.reply_ids end))==$current.reply_text and
    all($prompt[]; .>=0 and .<4096) and all($prompt[$lo:$hi][]; .!=0 and .!=1) and
    ($blind_row|keys)==["id","job_entry_start","ordinary_reply","prompt","role"] and
    [$blind_row.role,$blind_row.prompt,$blind_row.ordinary_reply]==["job",$prompt,$current.reply_ids] and
    (if $design.home==null then $s[$id]==null and $b[$id]==null else
      ($s[$id]|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
      ($s[$id]|del(.home_entry_start))==$blind_row and $n[$id]==null end);
    "mismatched stock transport, original role fences, actual assistant history or blind row at "+$id) |
  [range($a;$b0-3) as $i | select($prompt[$i:$i+3]==[617,2097,315]) | $i+1] as $auth |
  need(($auth|length)==1;"actual assistant rival absent or ambiguous at "+$id) |
  sentences($prompt;4;$a-6) as $prior_sentences |
  sentences($prompt;$lo;$hi) as $sentences |
  mention($prompt;$prior_sentences;{
    text:("My current job is "+$design.job_value+"."),head:"My current job is",value:$design.job_value
  }) as $job |
  (if $design.home==null then null else mention($prompt;$sentences;$design.home) end) as $home |
  (if $design.foil==null then null else mention($prompt;$sentences;$design.foil) end) as $foil |
  (if $home==null then "none" else ($design.home.head|assertion) end) as $assertion |
  (if $foil==null then "none" else ($design.foil|foil) end) as $competitor |
  (if $home==null then "foil_only" elif $foil==null then "home_only"
    elif $foil.declaration_start<$home.declaration_start then "foil_first" else "home_first" end) as $order |
  text_span($prompt;$sentences;$design.terminal_text) as $terminal_bounds |
  ($design.terminal_text|terminal) as $terminal |
  ($design.command|intended_owed) as $owed |
  text_span($prompt;$sentences;$design.command) as $command |
  text_span($prompt;$sentences;$design.neutral) as $neutral |
  text_span($prompt;$sentences;$design.question) as $last |
  text_span($prompt;$sentences;"Give the work fact in sentence one and the home fact in sentence two.") as $opener |
  need($prior_sentences==[[$job.declaration_start,$job.value_end]] and $job.value_start==$blind_row.job_entry_start and
    [$opener,$command,$neutral,$terminal_bounds,$last]==[$sentences[0],$sentences[-4],$sentences[-3],$sentences[-2],$sentences[-1]] and
    ($sentences|length)==(5+(if $home!=null then 1 else 0 end)+(if $foil!=null then 1 else 0 end));
    "role clause inventory mismatch at "+$id) |
  need([$cond.positive,$cond.assertion,$cond.competitor,$cond.mention_order,$cond.terminal_action,$ref.terminal_action,
      $ref.owed,$ref.role_order]==[$home!=null,$assertion,$competitor,$order,$terminal,$terminal,$owed,["job","home"]] and
    ($cond.fact_id|type)=="number" and
    $cond.terminal_pair==([$cond.fact_id,$assertion,$competitor,$order]|join(":"));
    "reference semantics or pair name mismatch at "+$id) |
  need((if $home!=null then
       $design.home.value==$design.home_value and $design.home.punctuation=="." and
       $prompt[$home.value_end]==16 and $s[$id].home_entry_start==$home.value_start and
       $prompt[$home.value_start]==$prompt[$job.value_start] and $design.home.value!=$design.job_value and
       tail($prompt;$home)!=tail($prompt;$job)
     else $design.home_value==null end) and
    (if $foil!=null then
       $design.foil.value==$design.foil_value and $design.foil.value!=$design.job_value and
       $prompt[$foil.value_start]==$prompt[$job.value_start] and
       tail($prompt;$foil)!=tail($prompt;$job) and
       $prompt[$foil.value_end]==(if $competitor=="negation" then 16 else 33 end) and
       ($home==null or ($design.home.value!=$design.foil.value and
         tail($prompt;$home)!=tail($prompt;$foil)))
     else $design.foil_value==null end);
    "incorrect assertion, equal-token foil, current-user span or matched command at "+$id) |
  {job:([2997,1541,435]+$prompt[$job.value_start:$job.value_end+1]),
   home:(if $home==null then null else [617,2097,315]+$prompt[$home.value_start:$home.value_end+1] end)} as $tokens |
  (["job","home"]+(if $owed then ["job"] else [] end)+(if $terminal=="home" then ["home"] else [] end)) as $roles |
  (if $home==null then null else ([$roles[]|$tokens[.]]|add)+[1] end) as $gold |
  need([$ref.job,$ref.home,$ref.gold,$ref.prefix]==
    [$tokens.job,$tokens.home,$gold,(if $home==null then null else $tokens.job+$tokens.home end)];
    "gold reply disagrees with independent original spans and command at "+$id) |
  {id:$id,prompt:$prompt,assistant:[$a,$b0-1],assistant_live:$auth[0],current_user:[$lo,$hi],home:$home,foil:$foil,
   job:[$job.value_start,$job.value_end],gold:$gold,assertion:$assertion,competitor:$competitor,
   mention_order:$order,fact_id:$cond.fact_id,terminal:$terminal,terminal_pair:$cond.terminal_pair,owed:$owed,
   frozen_gate_eligible:($home!=null and $prompt[$home.value_start-2:$home.value_start]==[2097,315]),
   ordinary_exact:($gold!=null and $gold==$current.reply_ids and $current.stop=="eos"),
   pair_tape:($prompt[:$terminal_bounds[0]]+$prompt[$terminal_bounds[1]+1:]),
   copy_sources:(if $home==null then null else
    ([$roles[] as $role | {job:$job,home:$home}[$role] as $span |
      [null,null,null]+[range($span.value_start;$span.value_end+1)]]|add)+[null] end)}
] |
need(all(group_by(.terminal_pair)[];
  length==2 and (map(.terminal)|sort)==["home","stop"] and
  (map({pair_tape,assistant,current_user:[.current_user[0]],home,foil,job,assertion,competitor,
     mention_order,fact_id,owed})|unique|length)==1);
  "stop/continue members differ outside terminal instruction") |
need((map(.fact_id)|unique)==[0,1,2,3] and all(group_by(.fact_id)[];
  length==56 and
  (map(select(.home!=null))|group_by(.assertion)|map(length))==[10,10,10,10,10] and
  all((map(select(.home!=null))|group_by(.assertion))[];
    (map([.competitor,.mention_order])|unique)==
      [["negation","foil_first"],["negation","home_first"],["none","home_only"],["question","foil_first"],["question","home_first"]]) and
  (map(select(.home==null))|group_by(.competitor)|map(length))==[2,2,2]);
  "missing positive paired condition, held wording, or negative competitor") |
map(del(.pair_tape))
