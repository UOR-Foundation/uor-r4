def require($pass; $message): if $pass then . else error($message) end;
def offsets($tape; $needle):
  [range(0; ($tape|length)-($needle|length)+1) | . as $i |
   select($tape[$i:$i+($needle|length)] == $needle)];
def valid_address: type == "number" and . >= 0 and . < 4294967295 and floor == .;
def address: if valid_address then . else null end;
def named($w): if $w == null then null else
  {token:$w[22], source:($w[21]|address), entry:$w[16:21]} end;
def physical($read; $tape):
  $read != null and ($read.source|valid_address) and $read.source < ($tape|length)
  and $tape[$read.source] == $read.token;
def stop($ids):
  if $ids[-1] == 1 then "eos" elif ($ids|length) == 48 then "max_tokens" else "reader_exhausted" end;
def first_wrong($expected; $ids; $status):
  first(range(0; ([$expected,$ids]|map(length)|max)) as $i |
    select($expected[$i] != $ids[$i]) |
    {offset:$i, expected:$expected[$i], actual:$ids[$i], reason:
      (if $ids[$i] == null then "missing" elif $expected[$i] == null then "extra"
       elif $ids[$i] == 1 then "early_eos" else "wrong_token" end)}) //
  (if $status == "unreached" then {offset:0, reason:"unreached"} else null end);

def capture($turn; $tag):
  $turn.question_reader_trace as $trace |
  $trace[$tag] as $steps | $trace.home_release_no_read[$tag] as $ended |
  require($trace.schema == "uor-r4.question-reader-trace/1" and ($trace.first|type)=="array"
    and ($steps==null or (($steps|type)=="array" and ($steps|length)<=48
      and all($steps[]; (.words|type)=="array" and (.words|length)==23
        and all(.words[]; type=="number" and floor==. and .>=0 and .<=4294967295)))); "invalid trace steps") |
  if $steps==null then
    require($tag=="retry" and $ended==null; "terminal read without a traced pass") | null
  else
    [$steps[].words[22]] as $ids | stop($ids) as $status |
    require(($ids[:-1]|index(1))==null and ($ended==null or $status=="reader_exhausted");
      "invalid EOS or no-read record") |
    {steps:$steps, ids:$ids, status:$status, terminal:$ended}
  end;

def loci($row; $prompt; $base; $sealed):
  $prompt[$base:] as $suffix | ($prompt|length) as $start |
  require($suffix[:4]==[201,55,2728,28] and $suffix[-6:]==[201,35,560,652,714,28];
    "unexpected user/assistant role framing") |
  ($row.units // [] | map(select(.role=="job")) | first // null) as $job |
  ($row.units // [] | map(select(.role=="home")) | first // null) as $home |
  offsets($suffix; [1601,435,627,280,456,275,349,1541,33]) as $query |
  (if $query == [($suffix|length)-15] then $base+$query[0]+7 else null end) as $question |
  (if $job==null then null else $base+$job.source_start-2 end) as $declaration |
  offsets($suffix[4:-6]; [2997,1541]) as $rivals |
  (if ($rivals|length)==1 then $base+4+$rivals[0] else null end) as $rival |
  require($sealed==null or ($sealed.declaration_job+$base==$declaration and
    $sealed.query_job+$base==$question and $sealed.rival_opener+$base==$rival and
    $prompt[$rival:$rival+3]==$sealed.rival_ids and
    $prompt[$question]==1541 and $prompt[$declaration]==1541 and
    $sealed.generated_target_ids==$job.opener and
    $sealed.shared_value_id==$job.body[0] and $sealed.shared_value_id==$home.body[0] and
    $sealed.job_value_successor_id==$job.body[1] and $sealed.home_value_successor_id==$home.body[1]);
    "sealed address lanes disagree with actual tape or exact target") |
  {question:$question, declaration:$declaration, rival:$rival, user:[$base+4,$start-6],
   job_value:(if $job==null then null else [$base+$job.source_start,$base+$job.source_period] end),
   home_value:(if $home==null then null else [$base+$home.source_start,$base+$home.source_period] end)};

def role($source; $loci):
  if $source==null then null
  elif $source==$loci.question then "question"
  elif $source==$loci.declaration then "declaration"
  else "other" end;
def anchor_lifetime($site; $tape; $user; $role; $delimiter):
  $site.role==$role and ($site.source|valid_address) and ($site.delimiter|valid_address)
  and $site.source >= $user[0] and $site.source < $site.delimiter and $site.delimiter < $user[1]
  and $tape[$site.source]==$site.token and $tape[$site.delimiter]==$delimiter;
def anchor($record; $w; $at; $tape; $loci; $policy):
  named($w) as $emitted |
  ($record.decision == "changed") as $changed |
  ($record.native.source != $record.selected_source) as $address_diff |
  require($record.policy==$policy and $at==1 and $record.offset==1
    and $record.emitted_id==$emitted.token and $record.selected_source==$emitted.source
    and ($record.decision=="changed" or $record.decision=="unchanged" or $record.decision=="refused")
    and $changed==$address_diff and
    (if $record.decision=="refused" then $record.refusal!=null else
      $record.refusal==null and $record.ordinary==$record.native and $record.native.entry==$emitted.entry
      and physical($record.native; $tape) and physical($emitted; $tape)
      and anchor_lifetime($record.question;$tape;$loci.user;"question";33)
      and anchor_lifetime($record.declaration;$tape;$loci.user;"declaration";16)
      and $record.native.token==$emitted.token and $record[$record.native_role].source==$record.native.source
      and $record[$record.selected_role].source==$emitted.source
      and ($loci.question==null or $record.question.source==$loci.question)
      and ($loci.declaration==null or $record.declaration.source==$loci.declaration)
      and ($policy=="native" or $record.selected_role==$policy) end);
    "first-job anchor failed tape/identity check at offset " + ($at|tostring)) |
  $record + {at:$at, terminal:($w==null), emitted:$emitted,
    sealed_native_role:role($record.native.source; $loci), sealed_emitted_role:role($emitted.source; $loci)};

def release_bounds($witness): [$witness.origin.source,$witness.origin.period];
def release_physical($witness; $tape; $steps; $generated_start; $user):
  ($witness.generated_value|valid_address) and ($witness.generated_period|valid_address)
  and $witness.generated_value >= $generated_start
  and $witness.generated_value <= $witness.generated_period and $witness.generated_period < ($tape|length)
  and ($witness.origin.source|valid_address) and ($witness.origin.period|valid_address)
  and $witness.origin.source >= $user[0] and $witness.origin.period < $user[1]
  and $witness.origin.source <= $witness.origin.period and $tape[$witness.origin.period]==16
  and $tape[$witness.generated_value:$witness.generated_period+1]==
      $tape[$witness.origin.source:$witness.origin.period+1]
  and all(range($witness.generated_value; $witness.generated_period+1); . as $g |
     $steps[$g-$generated_start].words[21]==$witness.origin.source+$g-$witness.generated_value);
def release($record; $expected; $ids; $steps; $at; $tape; $start; $loci):
  named($steps[$at].words) as $emitted |
  require(if $record.decision=="selected" then $record.selected==$emitted and
    $record.release.home.generated_period==$start+$at-1 and
    $steps[$at-1].words[21]==$record.release.home.origin.period and
    $steps[$at].words[14]==$record.release.home.origin.period and
    (if $record.action=="repeat" then $emitted.source==$start and
       $emitted.entry==[5,0,0,0,0] and physical($emitted;$tape)
     else $record.action=="stop" and $emitted.source==null and $emitted.token==1 end)
    else $record.selected==null end; "release did not emit its trace decision") |
  {at:$at, decision:$record.decision, action:$record.action, reason:$record.reason,
   selected:$record.selected, native:$record.native, emitted:$ids[$at],
   release:$record.release, terminal:($ids[$at]==null),
   prefix_exact:($ids[:$at]==$expected[:$at]),
   job_source_correct:(if $loci.job_value==null then null
     else release_bounds($record.release.job)==$loci.job_value end),
   home_source_correct:(if $loci.home_value==null then null
     else release_bounds($record.release.home)==$loci.home_value end),
   physical_release:(release_physical($record.release.job;$tape;$steps;$start;$loci.user) and
      release_physical($record.release.home;$tape;$steps;$start;$loci.user))};

def rival($tape; $loci; $opener; $next):
  $loci.user as [$lo,$hi] |
  [range($lo;$hi) | select($tape[.] == $opener)] as $same |
  [$same[] | select(.+1 < $hi and $tape[.+1] == $next)] as $matched |
  (if ($matched|length)>0 then $matched else $same end) as $candidates |
  if ($candidates|length)==0 then {reason:"no_user_rival"}
  elif ($candidates|length)!=1 then {reason:"ambiguous_user_rival"}
  else $candidates[0] as $source |
    {anchor:$source, anchor_token:$opener,
     successor:(if $source+1 < $hi then {source:($source+1),token:$tape[$source+1],entry:[6,0,0,0,0]} else null end),
     reason:(if $source+1 < $hi then "wrong_anchor" else "missing_user_successor" end)}
  end;
def successor($record; $policy; $w; $previous; $at; $tape; $start; $loci):
  named($w) as $emitted | named($previous.words) as $opener |
  ($tape[$start+1]) as $next |
  (if $policy=="wrong-user" then rival($tape;$loci;$opener.token;$next) else null end) as $rival |
  require(($previous.home_release_action | .decision=="selected" and .action=="repeat")
    and $previous.home_release_action.selected==$opener and $previous.home_release_action.release==$record.release
    and $record.policy==($policy|gsub("-";"_")) and $record.output==$start+$at
    and $record.opener_output==$start+$at-1 and $record.opener==$opener
    and $opener.entry==[5,0,0,0,0] and $opener.source==$start and physical($opener;$tape)
    and $tape[$record.opener_output]==$opener.token and $record.generated_successor_token==$next
    and $record.emitted==$emitted and $record.emitted_output==(if $w==null then null else $start+$at end)
    and ($w==null or $w[14]==$start) and $start+1<$record.opener_output;
    "successor without an exact emitted repeat opener at offset " + ($at|tostring)) |
  require(if $policy=="generated" then
      $record.decision=="selected" and $record.reason==null and $record.selected==$emitted
      and physical($emitted;$tape) and $emitted.source==$start+1 and $emitted.entry==[6,0,0,0,0]
      and $record.proposed=={anchor:$start,anchor_token:$opener.token,successor:$emitted}
    elif $policy=="wrong-user" then
      $record.decision=="refused" and $record.selected==null and $emitted==$record.native
      and $record.reason==$rival.reason
      and $record.proposed==(if $rival.anchor==null then null else $rival|del(.reason) end)
    else $policy=="native" and $record.decision=="native" and $record.reason==null
      and $record.selected==null and $emitted==$record.native and $record.proposed==null
    end; "successor intervention/control disagrees with tape at offset " + ($at|tostring)) |
  $record + {at:$at, terminal:($w==null), same_pair:(if $rival.successor==null then null
    else $rival.successor.token==$next end), rival_source_is_sealed:(if $rival.anchor==null or $loci.rival==null
    then null else $rival.anchor==$loci.rival end)};

def pass($row; $lane; $prompt; $loci; $job_policy; $successor_policy):
  if $lane==null then null else
    $row.expected as $expected | $lane.ids as $ids | $lane.steps as $steps |
    ($prompt|length) as $start |
    [range(0; ($steps|length)+(if $lane.terminal!=null then 1 else 0 end)) as $i |
      ($steps[$i] // $lane.terminal) as $step | ($prompt+$ids[:$i]) as $tape |
      {at:$i,
       anchor:(if $step.first_job_anchor==null then null else
         anchor($step.first_job_anchor; $step.words; $i; $tape; $loci; $job_policy) end),
       release:(if $step.home_release_action==null then null else
         release($step.home_release_action; $expected; $ids; $steps; $i; $tape; $start; $loci) end),
       successor:(if $step.repeat_successor==null then null else
         successor($step.repeat_successor; $successor_policy; $step.words; $steps[$i-1]; $i; $tape; $start; $loci) end)} |
      select(.anchor!=null or .release!=null or .successor!=null)] as $events |
    [$events[]|select(.release.action=="repeat" and .release.decision=="selected")|.at+1
      | select(.<48)] as $opportunities |
    require(($events|map(select(.anchor!=null))|length)<=1 and ($opportunities|length)<=1 and
      ($events|map(select(.release.decision=="selected" and (.release.physical_release|not)))|length)==0
      and (if $successor_policy==null then all($events[]; .successor==null)
      else ($events|map(select(.successor!=null)|.at))==$opportunities end);
      "release or one-shot successor census disagrees") |
    {ids:$ids, words:[$steps[].words], stop:$lane.status, terminal_receipt:($lane.terminal!=null),
     first_wrong:first_wrong($expected;$ids;$lane.status), exact:($ids==$expected and $lane.status=="eos"),
     opening:($ids[:3]), connector:named($steps[2].words), first_value:named($steps[3].words),
     decision_offset:$row.decision_offset,
     at_decision:(if $row.decision_offset==null then null else $row.decision_offset as $d |
       {opener:named($steps[$d].words), job:named($steps[$d+1].words),
        connector:named($steps[$d+2].words), first_value:named($steps[$d+3].words),
        through_end:$ids[$d:]} end),
     events:$events}
  end;

def main($row; $sealed; $group; $arm):
  (.record // .) as $run |
  .exit as $exit |
  $run.turns as $turns | $turns[0] as $first | $turns[1] as $second |
  require(($exit==null or $exit==0) and $run.schema=="uor-r4.uor-chat-discrete-script/1"
    and $run.protocol=="uor-r4.literal-role-dialogue/2" and $run.requested_turns==2
    and ($turns|length)>=1 and ($turns|length)<=2
    and [$turns[].user]==$row.turns[:($turns|length)]
    and ($row.first_prompt==null or $first.prompt_ids==$row.first_prompt)
    and (if $first.stop=="eos" then $second!=null else $second==null end)
    and $run.completed_turns==([$turns[]|select(.stop=="eos")]|length)
    and $row.expected[-1]==1 and ($row.expected[:-1]|index(1))==null;
    "invalid literal transcript or frozen target") |
  ($first.prompt_ids + $first.reply_ids) as $history | ($history|length) as $base |
  require($second==null or ($second.prompt_ids[:$base]==$history and
    ($row.second_suffix==null or $second.prompt_ids[$base:]==$row.second_suffix));
    "second-turn tape does not contain original generated history and bound suffix") |
  [$turns[] as $turn |
    capture($turn;"first") as $initial | capture($turn;"retry") as $retry |
    require(($retry//$initial).ids==$turn.reply_ids and ($retry//$initial).status==$turn.stop;
      "returned output does not match traced attempts") |
    {prompt:$turn.prompt_ids, initial:$initial, retry:$retry}] as $lanes |
  ($arm | split("-")) as $policies |
  (if ($policies|length)==1 then [null,null] else [$policies[0],($policies[1:]|join("-"))] end)
    as [$job_policy,$successor_policy] |
  (if $second==null then null else loci($row;$second.prompt_ids;$base;$sealed) end) as $loci |
  {id:$row.id, cohort:$group, arm:$arm, pair:$row.pair,
   completion:($row.completion // "stop"), wording:$row.wording, declaration_order:$row.order,
   declaration_order_label:(if $loci.job_value==null or $loci.home_value==null then null
       elif $loci.job_value[0]<$loci.home_value[0] then "job_first" else "home_first" end),
   target:$row.expected, loci:$loci, artifact:$run.artifact_sha256, reader:$run.question_reader_sha256,
   tokenizer:$run.tokenizer_sha256, prompt:$second.prompt_ids, reached:($second!=null),
   earlier:{prompt:$first.prompt_ids, reply:$first.reply_ids, stop:$first.stop,
     first_words:[$lanes[0].initial.steps[].words], retry_words:(if $lanes[0].retry==null then null
       else [$lanes[0].retry.steps[].words] end)},
   first:pass($row;$lanes[1].initial;$second.prompt_ids;$loci;$job_policy;$successor_policy),
   retry:pass($row;$lanes[1].retry;$second.prompt_ids;$loci;$job_policy;$successor_policy),
   returned:(if $second==null then null elif $lanes[1].retry==null then "first" else "retry" end)};

(input_filename | split("/")[-1] | rtrimstr(".json")) as $id |
(first($references[0][]|select(.id==$id)) // null) as $row |
(first($sites[0][]?|select(.id==$id)) // null) as $sealed |
try (require($row!=null and ($group!="fresh" or $sealed!=null); "unknown or unsealed input ID") |
  main($row;$sealed;$group;$arm)) catch error($group + "/" + $arm + "/" + $id + ": " + .)
