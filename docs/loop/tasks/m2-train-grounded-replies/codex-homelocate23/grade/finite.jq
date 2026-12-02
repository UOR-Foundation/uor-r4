def need($ok;$message): if $ok then . else error($message) end;
def text($tokens): [$tokens[]|$pieces[0][.]] | (add // []) | implode;
def addressed($prompt;$left;$right;$literal):
  [$left-1,(range($left;$right)|select(text([$prompt[.]])|IN(".","?","!","\n")))] as $ends |
  [range(1;($ends|length)) as $i |
   $ends[$i-1]+1 as $start | $ends[$i] as $end |
   select(text([$prompt[$end]])==".") |
   range($start+1;$end) as $value |
   select(text($prompt[$start:$value])==$literal) |
   {declaration_start:$start,value_start:$value,value_end:$end}];
def checked($raw;$status;$count;$current;$home;$job):
  . as $row | $raw.home_locator as $l |
  (if $home==null then null else $row.prompt[$home.value_start] end) as $token |
  need($raw.id==.id and $raw.prompt==.prompt and
     [$l.status,$l.current_user,$l.candidate_count,$l.candidate,$l.candidate_token]==
     [$status,$current,$count,$home,$token];
     "finite role/declaration witness disagrees for "+.id) |
  need(
    if $status=="accepted" then
      $l.source_verified and $l.same_token and $l.admitted_start==$home.value_start and
      $l.proposed_start==$home.value_start and $l.proposed_token==$token and ($raw.baseline.passes|length)>0
    else $l.admitted_start==null and ($l.source_verified|not) and
      $raw.baseline=={reply:[],steps:[],passes:[],empty_read_retry:null} and
      (if $status=="wrong_address" then
        $l.same_token and $l.proposed_start==$job and $job<$current[0] and
        $l.proposed_token==.prompt[$job] and $l.proposed_token==$token and $job!=$home.value_start
       else $l.proposed_start==null and $l.proposed_token==null and ($l.same_token|not) end)
    end;
    "finite admission or traced output disagrees for "+.id) |
  {status:$l.status,source_verified:$l.source_verified,proposed_start:$l.proposed_start,
   admitted_start:$l.admitted_start,generated_attempts:($raw.baseline.passes|length),emitted_eos:($raw.baseline.reply[-1]==1)};

{
  accepted:["canonical","first_sentence","between_clauses","after_question","replacement_same_first",
            "rival_unavailable","embedded_foil_and_real"],
  missing:["missing_current","earlier_assistant_mention","embedded_declaration","second_person_mention",
           "genuine_paraphrase","question_mark","unterminated_declaration","empty_declaration"],
  ambiguous:["ambiguous_same","ambiguous_distinct"]
} as $expectations |
($expectations|to_entries|map(.key as $key|.value[]|{key:("finite-"+.),value:$key})|from_entries) as $expected |
($auth[0]|INDEX(.id)) as $a |
($wrong[0]|INDEX(.id)) as $j |
($transport[0]|INDEX(.id)) as $t |
need(keys==["home_form","job_form","rows"] and [.home_form,.job_form]==[1553,1223] and
   (.rows|map(.id)|sort)==($expected|keys) and all([$a,$j,$t][]; keys==($expected|keys));
   "finite scenario census mismatch") |
[.rows[] | .id as $id | .prompt as $p | $t[$id].stock.turns as [$first,$second] |
  ($first.prompt_ids|length) as $assistant |
  ($assistant+($first.reply_ids|length)) as $fence |
  [$fence+4,($p|length)-6] as [$left,$right] |
  need(keys==["id","job_entry_start","ordinary_reply","prompt","role"] and .role=="job" and
    $t[$id].script.turns==[{user:$first.user},{user:$second.user}] and
    $t[$id].stock.schema=="uor-r4.uor-chat-discrete-script/1" and
    $t[$id].stock.protocol=="uor-r4.literal-role-dialogue/2" and
    $t[$id].stock.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
    $t[$id].stock.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    $t[$id].stock.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    ($first.reply_ids|last)==1 and $first.stop=="eos" and .ordinary_reply==$second.reply_ids and $p==$second.prompt_ids and
    $p[:4]==[0,55,2728,28] and $p[$assistant-6:$assistant]==[201,35,560,652,714,28] and
    $p[:$assistant]==$first.prompt_ids and $p[$assistant:$fence]==$first.reply_ids and
    $p[$fence:$left]==[201,55,2728,28] and $p[$right:]==[201,35,560,652,714,28] and
    text($p[4:$assistant-6])==" "+$first.user and text($p[$left:$right])==" "+$second.user;
    "finite prompt is not the recorded stock dialogue "+$id) |
  addressed($p;4;$assistant-6;" My current job is") as $job |
  addressed($p;$left;$right;" I currently live in") as $homes |
  $expected[$id] as $status |
  ($homes|length) as $count |
  (if $count==1 then $homes[0] else null end) as $home |
  need(($job|length)==1 and .job_entry_start==$job[0].value_start and
    $count==({"accepted":1,"missing":0,"ambiguous":2}[$status]) and
    ($id!="finite-earlier_assistant_mention" or (text($first.reply_ids[:-1])|contains(" live in")));
    "finite original tokens do not create the requested control "+$id) |
  (if $status!="accepted" then $status
   elif $p[$home.value_start]==$p[$job[0].value_start] then "wrong_address"
   else "rival_unavailable" end) as $foil |
  [$left,$right] as $current |
  {id:$id,current_user:$current,candidates:$homes,
   address_absolute:$home.value_start,address_relative:(if $home==null then null else $home.value_start-$left end),
   original_home_tokens:(if $home==null then [] else $p[$home.value_start:$home.value_end] end),
   auth:checked($a[$id];$status;$count;$current;$home;$job[0].value_start),
   early_job:checked($j[$id];$foil;$count;$current;$home;$job[0].value_start)}
] |
(INDEX(.id)) as $cases |
$cases["finite-canonical"] as $canon |
$cases["finite-replacement_same_first"] as $replace |
need(([$cases["finite-canonical","finite-first_sentence","finite-between_clauses","finite-after_question"].address_absolute]
          |unique|length)==4 and
     ([$cases["finite-canonical","finite-first_sentence","finite-between_clauses","finite-after_question"].address_relative]
          |unique|length)==4 and
     $cases["finite-first_sentence"].candidates[0].declaration_start==$cases["finite-first_sentence"].current_user[0] and
     $canon.address_absolute==$replace.address_absolute and
     $canon.original_home_tokens[0]==$replace.original_home_tokens[0] and
     $canon.original_home_tokens!=$replace.original_home_tokens and
     $cases["finite-rival_unavailable"].early_job.status=="rival_unavailable";
     "finite relocation or source-token sensitivity control did not separate the intended operands")
