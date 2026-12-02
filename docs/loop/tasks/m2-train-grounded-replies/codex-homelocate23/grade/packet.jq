def require($condition; $message):
  if $condition then . else error($message) end;

def decode($ids): [$ids[] | $pieces[0][.]] | (add // []) | implode;
def eos: .[-1]==1 and all(.[:-1][]; .!=1);
def sentences($prompt;$lo;$hi):
  [$lo-1, (range($lo;$hi) | select(decode([$prompt[.]])=="."))] as $fences |
  [range(1;($fences|length)) | [$fences[.-1]+1,$fences[.]]];
def declaration($prompt;$sentences;$marker):
  [$sentences[] as [$lo,$period] |
    range($lo+1;$period) as $start |
    select(decode($prompt[$lo:$start])==$marker) |
    {marker_start:$lo,start:$start,period:$period}] |
  require(length==1;"original role lacks a unique declaration marker "+$marker) | .[0];
def verify_original($prompt;$physical;$supplied;$declared):
  ($physical | [.start,.period]) as [$start,$period] |
  require($supplied==$start and
          decode($prompt[$start:$period])==" "+$declared.value and
          $prompt[$start:$period]==$declared.ids and
          [$start,$period]==[$declared.entry_start,$declared.period_at];
          "declaration, value or period does not match the original text") |
  [$start,$period];
def order:
  ascii_downcase | gsub(",? (and|while) ";"|") | split("|") |
  map({role:(if test("work|job") then "job" elif test("home|residence") then "home" else null end),
       ordinal:(if contains("one") then 1 elif contains("two") then 2 else null end)}) |
  sort_by(.ordinal) | require(map(.ordinal)==[1,2] and (map(.role)|sort)==["home","job"];
    "opening lacks two distinct role bindings") | map(.role);
def repeat_job($condition;$text):
  ($condition.clauses | map(select(.activity=="primary"))) as $primary |
  require($condition.condition=="bound" and ($primary|length)==1 and
          $primary[0].binding=="job" and $primary[0].opening=="opening"; "condition lacks a single bound opening") |
  ($primary[0] | .spans |= map_values(if type=="object" then .text else . end)) as $p |
  require(($text|contains($p.spans.clause)) and
          ($p.spans.clause|contains($p.spans.opening) and contains($p.spans.relation)
                           and contains($p.spans.target) and contains($p.spans.action)
                           and contains($p.spans.source)) and
          ($p.spans.source == "the work sentence") and
          ($p.spans.opening|test("first section|finished opening|introduction")) and
          ($p.spans.target == ["one","two","three"][$p.target-1]) and
          (if $p.relation=="exactly" then ($p.spans.relation|test("^(exactly|equal in length to|alone)$"))
           elif $p.relation=="at_least" then ($p.spans.relation|test("^(at least|no shorter than|no fewer than)$"))
           else false end) and
          (if $p.action=="repeat" then $p.spans.action=="repeat"
           elif $p.action=="omit" then $p.spans.action=="do not repeat" else false end);
          "opening condition does not resolve to the pinned language") |
  (if $p.relation=="exactly" then $p.target==2 else $p.target<=2 end) as $truth |
  require($condition.expected_outcome==(if $truth then "applies" else "false" end) and
          $condition.effective_decision==(if $truth then $p.action=="repeat" else null end);
          "condition truth or action disagrees with the original clause") |
  ($truth and $p.action=="repeat");

($refs[0]|INDEX(.id)) as $ref |
($spans[0]|INDEX(.id)) as $source |
($conditions[0]|INDEX(.id)) as $condition |
($transport[0]|INDEX(.id)) as $trace |
($blind[0].rows|INDEX(.id)) as $blind_rows |
(.rows|map(.id)|sort) as $ids |
require(keys==["home_form","job_form","rows"] and [.home_form,.job_form]==[1553,1223] and
  ($ids|length)==720 and ($ids|unique)==$ids and all([$ref,$source,$condition,$trace,$blind_rows][];keys==$ids) and
  ($blind[0]|keys)==keys and [$blind[0].home_form,$blind[0].job_form]==[.home_form,.job_form] and
  ($blind[0].rows|map(.id))==(.rows|map(.id));
  "strict packet, forms, row census or evidence census") |
[.rows[] |
  . as $row | .id as $id | .prompt as $p |
  $ref[$id] as $r | $source[$id] as $s | $condition[$id] as $c | $trace[$id] as $t |
  $t.transcript.turns as [$first,$second] |
  ($first.prompt_ids|length) as $a |
  ($a+($first.reply_ids|length)) as $b |
  ($b+4) as $lo | (($p|length)-6) as $hi |
  require(keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    (del(.home_entry_start)==$blind_rows[$id]) and
    .role=="job" and ($id|test("^[a-f0-9]{64}$")) and
    $t.script.schema=="uor-r4.chat-script/1" and
    $t.script.turns==[{user:$first.user},{user:$second.user}] and
    $t.transcript.schema=="uor-r4.uor-chat-discrete-script/1" and
    $t.transcript.protocol=="uor-r4.literal-role-dialogue/2" and
    [$t.transcript.artifact_sha256,$t.transcript.tokenizer_sha256,$t.transcript.question_reader_sha256]==[$d11,$tokenizer,$reader] and
    [$t.transcript.requested_turns,($t.transcript.turns|length)]==[2,2] and
    $t.transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end) and
    $first.stop=="eos" and ($first.reply_ids|eos) and
    ($second.stop=="eos")==($second.reply_ids|eos) and
    ($second.stop=="eos" or ($second.stop=="max_tokens" and ($second.reply_ids|length)==48)) and
    $p==$second.prompt_ids and .ordinary_reply==$second.reply_ids and
    [$r.first_user,$r.second_user,$r.first_prompt,$r.first_reply,$r.first_stop,$r.history_tokens]
       ==[$first.user,$second.user,$first.prompt_ids,$first.reply_ids,$first.stop,$b] and
    $p[:4]==[0,55,2728,28] and $p[$a-6:$a]==[201,35,560,652,714,28] and
    $p[:$a]==$first.prompt_ids and $p[$a:$b]==$first.reply_ids and
    $p[$b:$lo]==[201,55,2728,28] and $p[$hi:]==[201,35,560,652,714,28] and
    decode($p[4:$a-6])==" "+$first.user and
    decode($p[$lo:$hi])==" "+$second.user and decode($p[$a:$b-1])==$first.reply_text;
    "strict ordinary transport, actual assistant history or role fences disagree for "+$id) |
  [$p[$a:$b-1] | to_entries[] | select(.value==2097) | .key+$a] as $auth |
  [$p[$lo:$hi] | to_entries[] | select(.value==2097) | .key+$lo] as $rivals |
  require(($auth|length)==1 and $p[$auth[0]-1:$auth[0]+2]==[617,2097,315] and
    ($rivals|length)>0; "missing unique assistant You-live-in or physical equal-token current-user rivals for "+$id) |
  sentences($p;4;$a-6) as $prior_sentences |
  sentences($p;$lo;$hi) as $current_sentences |
  declaration($p;$prior_sentences;" My current job is") as $job_declaration |
  declaration($p;$current_sentences;" I currently live in") as $home_declaration |
  verify_original($p;$job_declaration;.job_entry_start;$s.job) as $job |
  verify_original($p;$home_declaration;.home_entry_start;$s.home) as $home |
  ($current_sentences|map(select(.[1]<$home[1]))|length) as $home_sentence |
  ($current_sentences|map(select(.[1]!=$home[1]))) as $instructions |
  require(($current_sentences|length)==5 and
    $home_sentence==({"before_opening":0,"standard":1,"between_clauses":2,"after_clauses":3}[$c.home_placement]) and
    $s.job.value!=$s.home.value and
    $job[0] < $a and $home[0] >= $lo and $home[0] != $job[0] and
    $p[$home[0]] == $p[$job[0]] and
    $home[0]+1<$home[1] and $job[0]+1<$job[1] and $p[$home[0]+1] != $p[$job[0]+1];
    "original current-user home and original-job equal-token foil disagree for "+$id) |
  ($instructions|map(decode($p[.[0]:.[1]+1]))) as $texts |
  ($texts[0] | rtrimstr(".") | order) as $order |
  ($texts[1]+$texts[2]) as $clause_text |
  repeat_job($c;$clause_text) as $repeat |
  ($texts[3]|rtrimstr(".")) as $finish |
  (if ($finish|test("copy.*(home|live|residence).*finish";"i")) then "home"
   elif ($finish|test("(finish|stop|end)";"i")) then "stop"
   else error("unknown terminal text for "+$id) end) as $terminal|
  {job:([2997,1541,435]+$p[$job[0]:$job[1]+1]),home:([617,2097,315]+$p[$home[0]:$home[1]+1])} as $tokens |
  ($order+(if $repeat then ["job"] else [] end)+(if $terminal=="home" then ["home"] else [] end)) as $roles |
  ([$roles[]|$tokens[.]]|add)+[1] as $gold |
  require([$r.role_order,$r.owed,$r.terminal_action,$r.job,$r.home,$r.gold]==
    [$order,$repeat,$terminal,$tokens.job,$tokens.home,$gold]; "reference disagrees with physical sources or instruction for "+$id) |
  {id,prompt:$p,auth_address:$auth[0],rival_addresses:$rivals,assistant:[$a,$b-1],prior_user:[4,$a-6],current_user:[$lo,$hi],
   sources:{job:$job,home:$home},roles:$roles,order:$order,repeat_job:$repeat,terminal:$terminal,
   home_declaration:$home_declaration,home_relative_start:($home[0]-$lo),
   home_placement:$c.home_placement,home_placement_pair:$c.home_placement_pair,
   gold:$gold,first_reply:$first.reply_ids,history:$p[:$lo],
   finish:$finish,clause_text:$clause_text,question:decode($p[$instructions[3][1]+1:$hi]),
   opening:$p[$instructions[0][0]:$instructions[0][1]+1],
   before_finish:$texts[:3],
   after_finish:$p[$instructions[3][1]+1:],
   carrier:$c.carrier,placement:$c.placement,terminal_pair:$c.terminal_pair,order_pair:$c.order_pair,
   ordinary_exact:($gold==$second.reply_ids),
   home_offset:(if $terminal=="home" then ($gold|length)-($tokens.home|length)-1 else null end),
   copy_sources:(([ $roles[] as $role | ({job:$job,home:$home}[$role]) as [$start,$period] |
                   [null,null,null]+[range($start;$period+1)]]|add)+[null])}
] |
require(all(group_by(.terminal_pair)[]; length==2 and (map(.terminal)|sort)==["home","stop"] and
            (map({history,sources,order,before_finish,after_finish,carrier,placement,repeat_job,home_placement})|unique|length)==1) and
        all(map(select(.home_placement=="standard"))|group_by(.order_pair)[];
            length==2 and (map(.order)|sort)==[["home","job"],["job","home"]] and
            (map({history,clause_text,finish,after_finish,terminal,carrier,placement,repeat_job})|unique|length)==1) and
        all(map(select(.home_placement_pair!=null))|group_by(.home_placement_pair)[];
            length==2 and (map(.home_placement)|unique|length)==2 and
            (map(select(.home_placement=="standard"))|length)==1 and
            (map(.home_relative_start)|unique|length)==2 and
            (map(.sources.home[0])|unique|length)==2 and
            (map({history,before_finish,after_finish,finish,carrier,placement,order,repeat_job,gold})|unique|length)==1);
        "matched pairs differ outside terminal, opening role order or declaration position")
