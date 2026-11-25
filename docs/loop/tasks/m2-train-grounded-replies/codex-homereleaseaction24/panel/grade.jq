def first_error($expected; $actual; $stop):
  first(range(0; ([($expected|length), ($actual|length)]|max)) as $i
    | select($expected[$i] != $actual[$i])
    | {offset:$i, expected:$expected[$i], actual:$actual[$i],
       reason:(if $actual[$i]==null then "missing" elif $expected[$i]==null then "extra"
          elif $actual[$i]==1 and $expected[$i]!=1 then "early_eos" else "token" end)}) //
  (if $stop != "eos" then
     {offset:($expected|length), expected:null, actual:null, reason:"termination"}
   else null end);

def valid_stop:
  (.reply_ids | type == "array" and length <= 48) and
  (if .stop == "eos" then
    (.reply_ids[-1]==1 and (.reply_ids|map(select(.==1))|length)==1)
  elif .stop=="max_tokens" then
    (.reply_ids|length==48 and index(1)==null)
  elif .stop=="reader_exhausted" then
    (.reply_ids|length<48 and index(1)==null)
  else false end);

def valid_run($row; $run):
  if $run.exit != 0 then $run.record == null else
    $run.record as $r | $r.turns as $t |
    ($r.schema == "uor-r4.uor-chat-discrete-script/1"
      and $r.artifact_sha256 == "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
      and $r.tokenizer_sha256 == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
      and $r.question_reader_sha256 == "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b"
      and $r.protocol == "uor-r4.literal-role-dialogue/2"
      and $r.requested_turns == 2 and ($t|length >= 1 and length <= 2)
      and $r.completed_turns == ([$t[]|select(.stop=="eos")]|length)
      and ($t | all(.[]; valid_stop
        and (.question_reader_trace.first|type=="array")
        and ((.question_reader_trace.retry // .question_reader_trace.first)|map(.words[22])) == .reply_ids))
      and ([$t[].user] == $row.turns[:($t|length)])
      and ($row.first_prompt == null or $row.first_prompt == $t[0].prompt_ids)
      and (if ($t|length)==2 then
        ($t[0].prompt_ids + $t[0].reply_ids) as $prefix |
        $t[0].stop=="eos" and $t[1].prompt_ids[:($prefix|length)]==$prefix
        and ($row.second_suffix == null or $t[1].prompt_ids[($prefix|length):]==$row.second_suffix)
      else $t[0].stop!="eos" end))
  end;

def address($step):
  $step.words[21] | if type == "number" and . < 4294967295 then . else null end;

# Reconstruct the original ladder's choice when no typed source was named.
# Matching a ladder copy proposal by ID alone is insufficient.
def selected_copy($step):
  $step.ladder as $l |
  if ($step.words[0] != 2 and $step.words[0] != 3) or address($step) != null or $l.copy == null
  then null else
    ([ $l.rows[].row | select(.output != null) ] | first // null) as $output |
    ([ $l.rows[].row | select(.trust != null and .trust != [0,0]) ] | first // null) as $judge |
    if $l.token==$step.words[22] and $l.copy.token==$step.words[22] and
      ($output==null or ($output.output!=$l.copy.token and $judge.trust[0]>$judge.trust[1]))
    then $l.copy else null end
  end;

def read_step($tape; $step):
  address($step) as $address |
  selected_copy($step) as $lower |
  ($address // $lower.source) as $physical |
  {token:$step.words[22], address:$address,
   token_at_address:(if $address==null then null else $tape[$address] end),
   ladder_selected_address:$lower.source,
   physical_address:$physical,
   physical_token:(if $physical==null then null else $tape[$physical] end),
   agreement:($step.agreement // false), native_copy:$step.ladder.copy,
   cursor:$step.ordinary_cursor, effective_read:$step.effective_read,
   home_entry:$step.home_entry, retained_opening:$step.retained_opening,
   home_release_action:$step.home_release_action};

def unit($prompt; $base; $expected; $steps; $ids):
  . as $u | ($u.output_start + ($u.opener|length)) as $entry |
  ($u.source_start + $base) as $source | ($u.source_period + $base) as $period |
  [$u.decoy_offsets[] + $base] as $decoys |
  [range($entry; [$entry+($u.body|length),($steps|length)]|min) as $i |
    read_step($prompt+$ids[:$i]; $steps[$i])] as $reads |
  read_step($prompt+$ids[:($entry-1)]; $steps[$entry - 1]) as $connector |
  [$source, $period] as $bounds |
  [$reads[].address] as $used |
  (if $u.rival_offset==null then null else $base+$u.rival_offset end) as $rival |
  (if $reads[0].address == $source and $reads[0].token == $u.body[0]
     and $reads[0].token_at_address == $u.body[0] then "exact"
   elif $reads[0].address != null then "wrong_address"
   elif $reads[0].token != null then "missing_address"
   else "unreached" end) as $entry_status |
  {role:$u.role, value:$u.value, output_start:$u.output_start, expected_addresses:$bounds,
   rival_address:$rival, expected_token:$u.body[0], expected_next_id:$u.body[1],
   rival_next_id:$u.rival_next_id,
   opener_correct:($ids[$u.output_start:$entry]==$u.opener),
   prefix_exact_through_opener:($ids[:$entry]==$expected[:$entry]),
   connector:($connector + {expected_address:($source - 1), expected_token:$u.opener[-1],
      exact:($connector.address==($source - 1) and $connector.token==$u.opener[-1])}),
   entry:$entry_status, equal_id_wrong_address:($entry_status=="wrong_address" and $reads[0].token==$u.body[0]),
   physical_exact_entry:($reads[0].physical_address==$source and $reads[0].token==$u.body[0]
      and $reads[0].physical_token==$u.body[0]),
   physical_equal_id_wrong_source:($reads[0].physical_address!=null and $reads[0].physical_address!=$source
      and $reads[0].token==$u.body[0] and $reads[0].physical_token==$u.body[0]),
   physical_equal_id_rival:($rival!=null and $reads[0].physical_address==$rival
      and $reads[0].token==$u.body[0] and $reads[0].physical_token==$u.body[0]),
   named_decoy:($reads[0].address != null and ($decoys | index($reads[0].address)) != null),
   through_period:($used == [range($source; $period + 1)]
      and [$reads[].token] == $u.body and [$reads[].token_at_address] == $u.body),
   physical_through_period:([$reads[].physical_address] == [range($source; $period + 1)]
      and [$reads[].token] == $u.body and [$reads[].physical_token] == $u.body),
   false_transfer:([range(0; $reads|length) as $i | $reads[$i] |
      select(.address != null and (.address != ($source+$i)
        or .token != $u.body[$i] or .token_at_address != $u.body[$i]))]|length>0),
   stalled:($entry_status=="exact" and $used[1]==$source),
   reversed:($entry_status=="exact" and $used[1]==($source+1) and $used[2]==$source),
   reads:$reads};

def locus($row; $turn; $base; $steps; $ids; $wrong; $pieces):
  if $wrong==null then null else
    $wrong.offset as $i |
    (first(($row.units // [])[] |
      (.output_start + (.opener|length)) as $entry |
      select($i >= $entry and $i < $entry + (.body|length)) |
      ($base + .source_start + $i - $entry)) // null) as $original |
    read_step($turn.prompt_ids+$ids[:$i];$steps[$i]) as $read |
    $wrong + {expected_piece:$pieces[($wrong.expected|tostring)],
      actual_piece:$pieces[($wrong.actual|tostring)],
      original_address:$original, selected:$read}
  end;

def attempt($row; $turn; $base; $steps; $stop; $pieces):
  [$steps[].words[22]] as $ids | $row.expected as $expected |
  (first_error($expected; $ids; $stop)) as $wrong |
  {steps:($ids|length), ids:$ids, stop:$stop,
   first_wrong:locus($row; $turn; $base; $steps; $ids; $wrong; $pieces), exact:($wrong==null),
   correct_opening:(if $row.units == null then null
     else $ids[:($row.units[0].opener|length)] == $row.units[0].opener end),
   units:[($row.units // [])[] | unit($turn.prompt_ids; $base; $expected; $steps; $ids)],
   cursor_events:[range(0; $steps|length) as $i | $steps[$i] |
      select(.ordinary_cursor != null and .ordinary_cursor.transition != "idle") |
      {at:$i,address:address(.),id:.words[22],event:.ordinary_cursor,
       prior_transition:(if $i>0 then $steps[$i - 1].ordinary_cursor.transition else null end)}],
   intervention_events:[range(0; $steps|length) as $i | $steps[$i] |
      select(.home_entry!=null or .retained_opening!=null) |
      {at:$i,address:address(.),id:.words[22],home_entry,retained_opening,effective_read,
       before_cursor,ordinary_cursor}],
   decision:(if $row.decision_offset!=null then
       $row.decision_offset as $i |
       ($ids[:$i]==$expected[:$i]) as $prefix |
       ($turn.prompt_ids|length) as $generated_job |
       read_step($turn.prompt_ids+$ids[:$i]; $steps[$i]) as $read |
       {offset:$i, expected:$expected[$i], actual:$ids[$i],
        previous_prefix_exact:$prefix,
        followed_intent:($ids[:$i+1]==$expected[:$i+1]),
        read:$read, first_generated_job_address:$generated_job,
        exact_stop:($prefix and $expected[$i]==1 and $ids[$i]==1
                    and ($ids|length)==($i+1) and $stop=="eos"),
        early_eos:($stop=="eos" and ($ids|length)-1 < $i),
        wrong_action_at_eos:($prefix and $stop=="eos" and
          (if $expected[$i]==1 then $ids[$i]==$expected[0]
           else $ids[$i]==1 end)),
        emitted_repeat_from_first_job:($prefix and $expected[$i]!=1 and $ids[$i]==$expected[$i]
          and $read.physical_address==$generated_job and $read.physical_token==$expected[$i]),
        equal_id_wrong_repeat_source:($prefix and $expected[$i]!=1 and $ids[$i]==$expected[$i]
          and $read.physical_address!=null and $read.physical_address!=$generated_job
          and $read.physical_token==$expected[$i])}
     else null end)};

def attempt_stop($steps):
  if $steps[-1].words[22]==1 then "eos" elif ($steps|length)==48 then "max_tokens"
  else "reader_exhausted" end;

def unreached($row):
  {steps:0,ids:[],stop:"unreached",exact:false,first_wrong:{offset:0,expected:$row.expected[0],actual:null,reason:"unreached"},
   correct_opening:(if $row.units==null then null else false end),
   units:[($row.units // [])[] | {role,value,output_start,opener_correct:false,entry:"unreached",
      through_period:false,false_transfer:false,expected_addresses:null,reads:[]}],
   cursor_events:[],intervention_events:[],decision:null};

def grade($row; $run; $pieces):
  if valid_run($row; $run)|not then error("invalid ordinary transcript: " + $row.id) else . end |
  ($run.record.turns // []) as $turns | $turns[1] as $turn |
  ($turn.question_reader_trace) as $trace |
  ($trace.retry != null) as $retry |
  (if $turn != null then
    ($turns[0].prompt_ids | length) + ($turns[0].reply_ids | length)
  else 0 end) as $base |
  (if $turn != null then attempt($row; $turn; $base; $trace.first; attempt_stop($trace.first); $pieces)
   else unreached($row) end) as $first |
  (if $turn != null then
      ($trace.retry // $trace.first) as $returned |
      if [$returned[].words[22]] != $turn.reply_ids then error("trace did not match returned reply: " + $row.id)
      else attempt($row; $turn; $base; $returned; $turn.stop; $pieces) end
    else unreached($row) end) as $returned |
  {exit:$run.exit,reached:($turn!=null),retry:$retry,first:$first,returned:$returned,
   reply:($turn.reply_ids // []),text:($turn.reply_text // ""),
   earlier_reply:($turns[0].reply_ids // []),earlier_stop:($turns[0].stop // "unreached"),
   earlier_retry:($turns[0].question_reader_trace.retry!=null),
   earlier_first_steps:($turns[0].question_reader_trace.first|length),
   first_forms:$trace.forms, native_forms:$trace.native_forms, role_acquisition:$trace.role_acquisition,
   home_handoff:$trace.home_handoff};

def indexed($rows; $ref):
  if ($rows|length) != ($ref|length)
    or ($rows|map(.id)|sort) != ($ref|map(.id)|sort)
    or ($rows|map(.id)|unique|length) != ($rows|length) then error("issued row coverage mismatch")
  else $rows|INDEX(.id) end;

def controls:
  [2997,1541,435,91,92,16,1] as $gold |
  {"missing_eos": (first_error($gold; $gold[:-1]; "reader_exhausted")
      == {offset:6,expected:1,actual:null,reason:"missing"}),
   "early_eos": (first_error($gold; ($gold[:3]+[1]); "eos")
      == {offset:3,expected:91,actual:1,reason:"early_eos"}),
   "extra_eos": (first_error($gold; ($gold+[1]); "eos")
      == {offset:7,expected:null,actual:1,reason:"extra"}),
   "wrong_stop": (first_error($gold; $gold; "reader_exhausted")
      == {offset:7,expected:null,actual:null,reason:"termination"}),
   "exact_eos": (first_error($gold; $gold; "eos")==null),
   "equal_id_wrong_address": (
      {role:"job",value:"fiction",output_start:0,source_start:3,source_period:5,decoy_offsets:[7],
       opener:$gold[:3],body:$gold[3:6]}
      | [0,0,435,91,92,16,0,91,73,16] as $prompt
      | [range(0; $gold|length) as $i | {words:([range(0; 21)|0]+
           [(if $i==3 then 7 else $i end),$gold[$i]])}] as $bad
      | unit($prompt; 0; $gold; $bad; $gold)
      | .entry=="wrong_address" and .equal_id_wrong_address and .named_decoy
        and .false_transfer and (.through_period|not) and .opener_correct),
   "exact_source_through_period": (
      {role:"job",value:"fiction",output_start:0,source_start:3,source_period:5,decoy_offsets:[7],
       opener:$gold[:3],body:$gold[3:6]}
      | [0,0,435,91,92,16,0,91,73,16] as $prompt
      | [range(0; $gold|length) as $i | {words:([range(0; 21)|0]+[$i,$gold[$i]])}] as $good
      | unit($prompt; 0; $gold; $good; $gold)
      | .entry=="exact" and .through_period and (.false_transfer|not) and .connector.exact),
   "unreached": (unreached({expected:$gold}) | .exact==false and .steps==0 and .first_wrong.reason=="unreached")
  } | if all(.[]; .==true) then . else error(tostring) end;

if $test then controls else
  ($codec[0].model.vocab | to_entries |
    map({key:(.value|tostring),value:(.key|sub("^Ġ";" "))}) | from_entries) as $pieces |
  $reference[0] as $ref |
  (indexed($raw; $ref)) as $by_id |
  [$ref[] as $row |
    {id:$row.id, pair:$row.pair, cohort:$row.cohort, role:$row.role,
     wording:$row.wording, fact:$row.fact, order:$row.order,
     completion:$row.completion, horizon:$row.horizon, decision_offset:$row.decision_offset,
     expected:$row.expected, expected_text:$row.expected_text,
     grade:grade($row; $by_id[$row.id]; $pieces)}]
end
