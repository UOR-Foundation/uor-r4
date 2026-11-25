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

def read_step($prompt; $step):
  address($step) as $address |
  {token:$step.words[22], address:$address,
   token_at_address:(if $address==null then null else $prompt[$address] end),
   agreement:($step.agreement // false), native_copy:$step.ladder.copy,
   cursor:$step.ordinary_cursor};

def unit($prompt; $base; $expected; $steps; $ids):
  . as $u | ($u.output_start + ($u.opener|length)) as $entry |
  ($u.source_start + $base) as $source | ($u.source_period + $base) as $period |
  [$u.decoy_offsets[] + $base] as $decoys |
  [$steps[$entry:($entry+($u.body|length))][] | read_step($prompt; .)] as $reads |
  read_step($prompt; $steps[$entry - 1]) as $connector |
  [$source, $period] as $bounds |
  [$reads[].address] as $used |
  (if $reads[0].address == $source and $reads[0].token == $u.body[0]
     and $reads[0].token_at_address == $u.body[0] then "exact"
   elif $reads[0].address != null then "wrong_address"
   elif $reads[0].token != null then "missing_address"
   else "unreached" end) as $entry_status |
  {role:$u.role, value:$u.value, output_start:$u.output_start, expected_addresses:$bounds,
   opener_correct:($ids[$u.output_start:$entry]==$u.opener),
   prefix_exact_through_opener:($ids[:$entry]==$expected[:$entry]),
   connector:($connector + {expected_address:($source - 1), expected_token:$u.opener[-1],
      exact:($connector.address==($source - 1) and $connector.token==$u.opener[-1])}),
   entry:$entry_status, equal_id_wrong_address:($entry_status=="wrong_address" and $reads[0].token==$u.body[0]),
   named_decoy:($reads[0].address != null and ($decoys | index($reads[0].address)) != null),
   through_period:($used == [range($source; $period + 1)]
      and [$reads[].token] == $u.body and [$reads[].token_at_address] == $u.body),
   false_transfer:([range(0; $reads|length) as $i | $reads[$i] |
      select(.address != null and (.address != ($source+$i)
        or .token != $u.body[$i] or .token_at_address != $u.body[$i]))]|length>0),
   stalled:($entry_status=="exact" and $used[1]==$source),
   reversed:($entry_status=="exact" and $used[1]==($source+1) and $used[2]==$source),
   reads:$reads};

def attempt($row; $turn; $base; $steps; $stop):
  [$steps[].words[22]] as $ids | $row.expected as $expected |
  (first_error($expected; $ids; $stop)) as $wrong |
  {steps:($ids|length), stop:$stop, first_wrong:$wrong, exact:($wrong==null),
   correct_opening:(if $row.units == null then null
     else $ids[:($row.units[0].opener|length)] == $row.units[0].opener end),
   units:[($row.units // [])[] | unit($turn.prompt_ids; $base; $expected; $steps; $ids)],
   cursor_events:[range(0; $steps|length) as $i | $steps[$i] |
      select(.ordinary_cursor != null and .ordinary_cursor.transition != "idle") |
      {at:$i,address:address(.),id:.words[22],event:.ordinary_cursor,
       prior_transition:$steps[$i - 1].ordinary_cursor.transition}],
   after_third:(if ($row.units|length) >= 3 then
       ($row.units[2].output_start+($row.units[2].opener|length)+($row.units[2].body|length)) as $i |
       {offset:$i, expected:$expected[$i], actual:$ids[$i],
        previous_prefix_exact:($ids[:$i]==$expected[:$i])}
     else null end)};

def attempt_stop($steps):
  if $steps[-1].words[22]==1 then "eos" elif ($steps|length)==48 then "max_tokens"
  else "reader_exhausted" end;

def unreached($row):
  {steps:0,stop:"unreached",exact:false,first_wrong:{offset:0,expected:$row.expected[0],actual:null,reason:"unreached"},
   correct_opening:(if $row.units==null then null else false end),
   units:[($row.units // [])[] | {role,value,output_start,opener_correct:false,entry:"unreached",
      through_period:false,false_transfer:false,expected_addresses:null,reads:[]}],
   cursor_events:[],after_third:null};

def grade($row; $run):
  if valid_run($row; $run)|not then error("invalid ordinary transcript: " + $row.id) else . end |
  ($run.record.turns // []) as $turns | $turns[1] as $turn |
  ($turn.question_reader_trace) as $trace |
  ($trace.retry != null) as $retry |
  (if $turn != null then
    ($turns[0].prompt_ids | length) + ($turns[0].reply_ids | length)
  else 0 end) as $base |
  (if $turn != null then attempt($row; $turn; $base; $trace.first; attempt_stop($trace.first))
   else unreached($row) end) as $first |
  (if $turn != null then
      ($trace.retry // $trace.first) as $returned |
      if [$returned[].words[22]] != $turn.reply_ids then error("trace did not match returned reply: " + $row.id)
      else attempt($row; $turn; $base; $returned; $turn.stop) end
    else unreached($row) end) as $returned |
  {exit:$run.exit,reached:($turn!=null),retry:$retry,first:$first,returned:$returned,
   reply:($turn.reply_ids // []),text:($turn.reply_text // ""),
   earlier_reply:($turns[0].reply_ids // []),earlier_stop:($turns[0].stop // "unreached"),
   earlier_retry:($turns[0].question_reader_trace.retry!=null),
   earlier_first_steps:($turns[0].question_reader_trace.first|length),
   first_forms:$trace.forms, native_forms:$trace.native_forms, role_acquisition:$trace.role_acquisition};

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
  $reference[0] as $ref |
  (indexed($baseline; $ref)) as $b | (indexed($role; $ref)) as $r |
  (indexed($cursor; $ref)) as $c | (indexed($combined; $ref)) as $a |
  [$ref[] as $row |
    {id:$row.id, pair:$row.pair, style:$row.style, cohort:$row.cohort,
     role:$row.role, wording:$row.wording, fact:$row.fact, order:$row.order, swap:$row.swap,
     expected:$row.expected, expected_text:$row.expected_text,
     baseline:grade($row; $b[$row.id]),role_only:grade($row; $r[$row.id]),
     cursor_only:grade($row; $c[$row.id]),combined:grade($row; $a[$row.id])}]
end
