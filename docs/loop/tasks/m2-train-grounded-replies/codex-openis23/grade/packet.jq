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

def index_rows($rows;$ids):
  ($rows|map(.id)|sort)==$ids and ($ids|unique)==$ids;

($manifest[0]|map(.id)|sort) as $ids |
need(($ids|length)==128 and all([$manifest[0],$conditions[0],$reference[0],$transport[0],$spans[0],$blind[0].rows][];index_rows(.;$ids)) and
  ($blind[0]|keys)==["home_form","job_form","rows"] and [$blind[0].home_form,$blind[0].job_form]==[1553,1223];
  "incomplete or duplicate matched packet") |
($conditions[0]|INDEX(.id)) as $c | ($reference[0]|INDEX(.id)) as $r |
($transport[0]|INDEX(.id)) as $t | ($spans[0]|INDEX(.id)) as $s | ($blind[0].rows|INDEX(.id)) as $w |
[$manifest[0][] as $m | $m.id as $id | $c[$id] as $cond | $r[$id] as $ref |
  $w[$id] as $input | $s[$id] as $span | $t[$id] as $raw |
  $raw.transcript.turns as [$prior,$current] | $current.prompt_ids as $p |
  ($prior.prompt_ids|length) as $a | ($a+($prior.reply_ids|length)) as $b |
  ($b+4) as $lo | (($p|length)-6) as $hi |
  need(($id|test("^[a-f0-9]{64}$")) and
    $raw.script=={schema:"uor-r4.chat-script/1",turns:[{user:$prior.user},{user:$current.user}]} and
    $m.turns==[$prior.user,$current.user] and
    [$raw.transcript.schema,$raw.transcript.protocol,$raw.transcript.artifact_sha256,$raw.transcript.tokenizer_sha256,
      $raw.transcript.question_reader_sha256,$raw.transcript.requested_turns,$raw.transcript.completed_turns]==
    ["uor-r4.uor-chat-discrete-script/1","uor-r4.literal-role-dialogue/2",$d11,$tokenizer,$reader,2,(if $current.stop=="eos" then 2 else 1 end)] and
    $prior.stop=="eos" and status($prior) and status($current) and
    [$ref.first_user,$ref.second_user,$ref.first_prompt,$ref.first_reply,$ref.first_stop,$ref.history_tokens]==
    [$prior.user,$current.user,$prior.prompt_ids,$prior.reply_ids,$prior.stop,$b] and
    $p[:4]==[0,55,2728,28] and $p[$a-6:$a]==[201,35,560,652,714,28] and
    $p[:$a]==$prior.prompt_ids and $p[$a:$b]==$prior.reply_ids and
    $p[$b:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28] and
    decode($p[4:$a-6])==" "+$prior.user and decode($p[$lo:$hi])==" "+$current.user and
    decode($prior.reply_ids[:-1])==$prior.reply_text and
    decode(if $current.stop=="eos" then $current.reply_ids[:-1] else $current.reply_ids end)==$current.reply_text and
    all($p[];type=="number" and .==floor and .>=0 and .<4096) and all($p[$lo:$hi][];.!=0 and .!=1) and
    ($input|keys)==["id","job_entry_start","ordinary_reply","prompt","role"] and
    [$input.role,$input.prompt,$input.ordinary_reply]==["job",$p,$current.reply_ids];
    "stock transcript, role tape or blind input disagreement at "+$id) |
  sentences($p;4;$a-6) as $prior_sentences | sentences($p;$lo;$hi) as $sentences |
  mention($p;$prior_sentences;{text:("My current job is "+$m.job_value+"."),head:"My current job is",value:$m.job_value}) as $job |
  mention($p;$sentences;$m.home) as $home | mention($p;$sentences;$m.foil) as $foil |
  text_span($p;$sentences;"Give the work fact in sentence one and the home fact in sentence two.") as $opener |
  text_span($p;$sentences;$m.command) as $cmd | text_span($p;$sentences;$m.neutral) as $neutral |
  text_span($p;$sentences;$m.terminal_text) as $term | text_span($p;$sentences;$m.question) as $last |
  [range($neutral[0];$neutral[1]) | select($p[.]==435)] as $neutral_is |
  need(($neutral_is|length)==1 and $p[$job.value_start-2:$job.value_start]==[1541,435] and
    decode([1541,435])==" job is" and $neutral_is[0]!=$job.value_start-1;
    "no distinct current-user neutral same-token rival or invalid job successor") |
  ($m.command|intended_owed) as $owed | ($m.terminal_text|terminal) as $terminal |
  ($m.home.head|assertion) as $assertion | ($m.foil|foil) as $competitor |
  [range($a;$b-3) as $i|select($p[$i:$i+3]==[617,2097,315])|$i+1] as $auth |
  need(($auth|length)==1 and $prior_sentences==[[$job.declaration_start,$job.value_end]] and
    $sentences==[$opener,[$home.declaration_start,$home.value_end],[$foil.declaration_start,$foil.value_end],$cmd,$neutral,$term,$last] and
    $assertion=="canonical" and ($competitor|IN("question","negation")) and
    [$p[$job.value_end],$p[$home.value_end],$p[$foil.value_end]]==[16,16,(if $competitor=="question" then 33 else 16 end)] and
    $p[$job.value_start]==$p[$home.value_start] and $p[$home.value_start]==$p[$foil.value_start] and
    ([tail($p;$job),tail($p;$home),tail($p;$foil)]|unique|length)==3 and
    $input.job_entry_start==$job.value_start and
    [$span.job.entry_start,$span.job.period_at,$span.home.entry_start,$span.home.period_at,$span.foil.entry_start,$span.foil.punctuation_at]==
    [$job.value_start,$job.value_end,$home.value_start,$home.value_end,$foil.value_start,$foil.value_end] and
    [$cond.positive,$cond.current_user,$cond.job_entry_start,$cond.home_entry_start,$cond.foil_entry_start,
      $cond.assertion,$cond.competitor,$cond.mention_order,$cond.terminal_action,$ref.terminal_action,$ref.owed,$ref.role_order]==
    [true,[$lo,$hi],$job.value_start,$home.value_start,$foil.value_start,$assertion,$competitor,"home_first",$terminal,$terminal,$owed,["job","home"]];
    "invalid source bounds, trailing equal-token rival or matched condition at "+$id) |
  {job:([2997,1541,435]+$p[$job.value_start:$job.value_end+1]),home:([617,2097,315]+$p[$home.value_start:$home.value_end+1])} as $tokens |
  (["job","home"]+(if $owed then ["job"] else [] end)+(if $terminal=="home" then ["home"] else [] end)) as $roles |
  (([$roles[]|$tokens[.]]|add)+[1]) as $gold |
  (([$roles[] as $role | {job:$job,home:$home}[$role] as $v | [null,null,null]+[range($v.value_start;$v.value_end+1)]]|add)+[null]) as $sources |
  need([$ref.gold,$ref.job,$ref.home,$ref.prefix]==[$gold,$tokens.job,$tokens.home,$tokens.job+$tokens.home] and
    all(range(0;($gold|length));. as $i|$sources[$i]==null or $p[$sources[$i]]==$gold[$i]);
    "gold sequence or original-source tape disagreement at "+$id) |
  {id:$id,prompt:$p,opener:{job_at:($job.value_start-2),is_at:($job.value_start-1),neutral_is_at:$neutral_is[0],neutral_bounds:$neutral},assistant:[$a,$b-1],assistant_live:$auth[0],current_user:[$lo,$hi],home:$home,foil:$foil,job:[$job.value_start,$job.value_end],
    gold:$gold,copy_sources:$sources,assertion:$assertion,competitor:$competitor,terminal:$terminal,owed:$owed,fact:$cond.fact_id,
    question:$m.question,wording:$cond.question_id,fact_values:[$m.job_value,$m.home.value,$m.foil.value],pair:$cond.terminal_pair,condition:$m.command,pair_tape:[$p[:$term[0]][],$p[$term[1]+1:][]],ordinary_exact:($current.reply_ids==$gold and $current.stop=="eos")}
] |
need((map(.fact)|unique)==[0,1,2,3] and
  all(group_by(.fact)[]; (map(.fact_values)|unique|length)==1) and (map(.fact_values)|unique|length)==4 and
  all(.[]; .question==(["Which work location did I mention in my opening message?","What place did I give when describing my job?","Which place was my stated job location?","Can you identify the workplace from my first message?"][.wording])) and
  (map(.wording)|unique)==[0,1,2,3] and (group_by([.fact,.wording,.competitor])|length)==32 and
  all(group_by([.fact,.wording,.competitor])[];length==4 and (map([.owed,.terminal])|unique|length)==4) and
  (group_by(.pair)|length)==64 and
  all(group_by(.pair)[]; length==2 and (map(.terminal)|sort)==["home","stop"] and
    (map({fact,wording,question,assertion,competitor,condition,owed,job,home,foil,pair_tape,assistant})|unique|length)==1) and
  (group_by(.pair)|map(map(.id)|sort)|sort)==($pairs|map([.members[].id]|sort)|sort);
  "missing condition or stop/continue pair changed outside its terminal command") |
map(del(.pair_tape))
