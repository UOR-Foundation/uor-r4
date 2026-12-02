# Recount directly from the ordinary process records and sealed reference.
def require($condition; $message): if $condition then . else error($message) end;
def terminal($record):
  if $record.stop=="eos" then
    $record.reply_ids[-1]==1 and ($record.reply_ids|indices(1))==[($record.reply_ids|length)-1]
  elif $record.stop=="max_tokens" then
    ($record.reply_ids|length)==48 and ($record.reply_ids|index(1))==null
  elif $record.stop=="reader_exhausted" then
    ($record.reply_ids|length)<48 and ($record.reply_ids|index(1))==null
  else false end;
def source($step; $tape):
  if $step==null then null else
    $step.words[21] as $source |
    if ($source|type)=="number" and $source!=4294967295 then
      {kind:"named",address:$source,id:$tape[$source],entry:$step.words[16:21]}
    else
      # Readback of the stock ladder arbitration. Copy with the same ID as
      # a trusted table still has no evidence that the copy won.
      (($step.ladder.rows // [])|map(.row | select(. != null and .output != null))|first) as $row |
      (($step.ladder.rows // [])|map(.row | select(. != null and .trust != [0,0]))|first) as $trust |
      $step.ladder.copy as $copy |
      if ($step.words[0]==2 or $step.words[0]==3) and $copy!=null
           and ($row==null or ($row.output!=$copy.token and $trust!=null and $trust.trust[0]>$trust.trust[1]))
           and $copy.token==$step.words[22] and $step.ladder.token==$copy.token
      then {kind:"ladder_copy",address:$copy.source,id:$tape[$copy.source]}
      else null end
    end
  end;
def observation($steps; $turn; $row; $outcome; $terminal_action):
  [$steps[].words[-1]] as $seq |
  ($seq|indices(1)) as $ends |
  require(($seq|length)<=48 and
          ($ends==[] or $ends==[($seq|length)-1]); "invalid EOS in "+$row.id) |
  (if $outcome!=null then require($seq==$turn.reply_ids; "returned trace differs from reply "+$row.id)
   else . end) |
  ($ends!=[]) as $eos |
  ($row.expected) as $expected |
  ($turn.prompt_ids|length)-($row.second_suffix|length) as $base |
  (first(range(0;[($seq|length),($expected|length)]|max) as $i |
         select($seq[$i]!=$expected[$i]) | $i) // null) as $n |
  (if $row.decision_offset==null then null else
    $row.decision_offset as $i |
    ($row.units[1] // null) as $home |
    ($steps[$i].home_release_action //
     (if ($seq|length)==$i then $terminal_action else null end)) as $action |
    (if $row.completion=="stop" then "stop" else "repeat" end) as $requested |
    {offset:$i, id:$seq[$i], expected:$expected[$i],
     exact_prefix:($seq[:$i]==$expected[:$i]), release:$steps[$i-1].ordinary_cursor,
     physical_home_prefix: (if $home==null then null else
       ($home.output_start+($home.opener|length)) as $start |
       ($home.source_start+$base) as $origin |
       [range(0; $home.body|length) as $j |
        $steps[$start+$j].words as $words |
        $words[21]==($origin+$j) and $words[22]==$home.body[$j]
         and $turn.prompt_ids[$origin+$j]==$home.body[$j]] | all
     end),
     action:$action, required_action:$requested, generated_job_opening:($turn.prompt_ids|length),
     action_matches_reference:($action.decision=="selected" and $action.action==$requested),
     used:source($steps[$i];$turn.prompt_ids+$seq[:$i])}
   end) as $at_release |
  {seq:$seq,eos:$eos,steps:($seq|length),
   stop:($outcome // (if $eos then "eos" elif ($seq|length)==48 then "max_tokens"
                      else "reader_exhausted" end)), exact:($eos and $seq==$expected),
   decision:$at_release,
   first_wrong: (if $seq==$expected then null else
     # Querying the mismatching token is conditional on its existence.
     {offset:$n,expected:$expected[$n],actual:$seq[$n],
      original_address: (first(($row.units // [])[] |
        (.output_start + (.opener|length)) as $entry |
        select($n >= $entry and $n < $entry + (.body|length)) |
        ($base + .source_start + $n - $entry)) // null),
      used:source($steps[$n];$turn.prompt_ids+$seq[:$n]),
      held:$steps[$n].held_before_agreement, ladder_copy:$steps[$n].ladder.copy,
      cursor:$steps[$n].ordinary_cursor, action:$steps[$n].home_release_action}
     end)};
def case($row):
  . as $raw | $raw.record as $r | $r.turns as $turns |
  ($turns[0].prompt_ids+$turns[0].reply_ids) as $history |
  require($raw.exit==0 and ($turns|length)==2 and $r.requested_turns==2 and
    $r.protocol=="uor-r4.literal-role-dialogue/2" and
    $r.schema=="uor-r4.uor-chat-discrete-script/1" and
    $r.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
    $r.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
    $r.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
    ($turns|all(.[];terminal(.))) and
    $turns[0].stop=="eos" and
    $r.completed_turns==([ $turns[] | select(.stop=="eos") ]|length) and
    ([$turns[].user]==$row.turns or $row.turns==null) and
    ($row.first_prompt==null or $turns[0].prompt_ids==$row.first_prompt) and
    $turns[1].prompt_ids[:($history|length)]==$history and
    ($row.second_suffix==null or $turns[1].prompt_ids[($history|length):]==$row.second_suffix) and
    ([$turns[0].question_reader_trace | (.retry // .first)[].words[-1]]==$turns[0].reply_ids);
    "ordinary transcript mismatch "+$row.id) |
  ($turns[1]) as $turn | $turn.question_reader_trace as $trace |
  require(($trace.first|type)=="array" and
    ($trace.retry==null or ($trace.retry|type)=="array"); "missing attempt trace "+$row.id) |
  {id:$row.id,pair:$row.pair,order:$row.order,cohort:$row.cohort,completion:$row.completion,
   expected:$row.expected,
   wording:$row.wording,fact:$row.fact,actual_earlier:$turns[0].reply_ids,
   actual_user:$turn.user,reply_text:$turn.reply_text,retry:($trace.retry!=null),
   first:observation($trace.first;$turn;$row;null;$trace.home_release_no_read.first.home_release_action),
   returned:observation(($trace.retry // $trace.first);$turn;$row;$turn.stop;
     (if $trace.retry!=null then $trace.home_release_no_read.retry.home_release_action
      else $trace.home_release_no_read.first.home_release_action end))};
($ref[0] | map({key:.id,value:.}) | from_entries) as $refs |
inputs as $row | $row |
  if $refs[$row.id] == null then error("unknown case "+$row.id) else case($refs[$row.id]) end
