# Raw protocol-2 transcript + same-ID reference. Canonical grades are a separate input.
def check(ok; message): if ok then . else error(message) end;
def absent: 4294967295;
def by_id:
  . as $rows | INDEX(.[]; .id) |
  check(length == ($rows | length); "duplicate ID");
def error_at($truth; $actual):
  if $truth == [] then null
  else first(range(0; ([($truth|length), ($actual|length)]|max)) as $i |
    select($truth[$i] != $actual[$i]) |
    {offset:$i, expected:$truth[$i], actual:$actual[$i],
     reason:(if $actual[$i]==null then "missing" elif $truth[$i]==null then "extra"
       elif $actual[$i]==1 then "early_eos" else "token" end)}) // null end;
def learned_read:
  . as $s | .words as $w |
  check($w == [$s.candidate.action.kind,$s.candidate.action.a,$s.candidate.action.b,
    $s.candidate.token,$s.candidate.source,$s.candidate.period,$s.state.completed,
    $s.state.recent[0],$s.state.recent[1],$s.state.cursor,$s.state.period]; "learned step words disagree") |
  {kind:$w[0], address:$w[4], token:$w[3], period:$w[5], cursor:$w[9], active_period:$w[10],
   completed:$w[6], prior_completed:$s.before.completed,
   prior_cursor:$s.before.cursor, prior_period:$s.before.period, prior:$s.before.previous,
   previous:$s.state.previous};
def saved_read: {address:.words[21], token:.words[22], prior_address:.words[14], saved_cursor:.ordinary_cursor};
def read_turn:
  . as $t | .role_action_trace as $r | .question_reader_trace as $q |
  ($r!=null and ($r.fallback|not)) as $take |
  (if $take then [$r.steps[]|learned_read] else [($q.retry // $q.first)[]|saved_read] end) as $returned |
  (if $take then $returned else [$q.first[]|saved_read] end) as $first |
  check(if $take then $q==null else $q!=null and ($r==null or $r.steps==[]) end;
    "invalid learned/saved trace selection") |
  check($t.reply_ids==[$returned[].token] and ($t.reply_ids[:-1]|index(1))==null and
    (($t.stop=="eos")==($t.reply_ids[-1]==1)) and (($t.stop=="max_tokens")==($t.reply_ids|length==48));
    "raw trace cannot reproduce reply IDs or stop") |
  {payload:{user,prompt_ids,reply_ids,stop,reply_text}, first:$first, reads:$returned,
   retry:($q.retry!=null), take:$take, role:$r};
def unit($tape; $base; $ids; $reads):
  . as $r | ($base+$r.source_start) as $source | ($base+$r.source_period) as $period |
  ($r.output_start+($r.opener|length)) as $start |
  check($r.body[-1]==16 and $period==$source+($r.body|length)-1 and $tape[$source:$period+1]==$r.body;
    "reference units disagree with raw physical tape") |
  ($ids[$r.output_start:$start]==$r.opener) as $opener |
  [range(0; $r.body|length) as $i |
    ($source+$i) as $address | $reads[$start+$i] as $read |
    ($i==0) as $first | ($address==$period) as $last |
    ($read.address==$address and $read.token==$tape[$address]) as $source_ok |
    (if $read.kind!=null then
      $read.period==$period and $read.kind==(if $first then 2 else 4 end) and
      (if $first then [$read.prior_cursor,$read.prior_period,$read.prior]==[absent,absent,null]
       else [$read.prior_cursor,$read.prior_period,$read.prior]==
         [$address,$period,[$address-1,$tape[$address-1]]] end) and
      (if $last then [$read.cursor,$read.active_period,$read.previous,$read.completed]==
          [absent,absent,null,$read.prior_completed+1]
       else [$read.cursor,$read.active_period,$read.previous,$read.completed]==
          [$address+1,$period,[$address,$tape[$address]],$read.prior_completed] end)
     else $read.saved_cursor.source==$address and
       (if $first then $read.saved_cursor.transition=="acquired" and $read.saved_cursor.period==$period
        elif $last then $read.saved_cursor.transition=="released" and $read.prior_address==$address-1
        else $read.saved_cursor.transition=="advanced" and $read.saved_cursor.period==$period and
          $read.prior_address==$address-1 end)
     end) as $cursor |
    {source:$source_ok,cursor:($source_ok and $cursor)}] as $writes |
  {opener:$opener,source:all($writes[];.source),cursor:all($writes[];.cursor),
   rival:($r.rival_offset!=null and $reads[$start].address==$base+$r.rival_offset and
     $reads[$start].token==$r.body[0] and $tape[$base+$r.rival_offset+1]!=$r.body[1])};
def lane($ref; $later; $base; $reads):
  [$reads[].token] as $ids |
  ($ids[-1]==1 and $ids==$ref.expected) as $exact |
  [$ref.units[]? | unit($later.payload.prompt_ids;$base;$ids;$reads)] as $units |
  $ref.decision_offset as $d |
  {exact:$exact, error:error_at($ref.expected;$ids),
    auth:($exact and ($units|length)>0 and all($units[];.opener and .cursor)),
    rival:any($units[];.rival), first_role:$units[0].opener,
    fourth:($exact and ($units|length)==4 and all($units[];.opener and .cursor)),
    verified_third:($d!=null and ($units|length)>=3 and $ids[:$d]==$ref.expected[:$d] and
      all($units[:3][];.opener and .cursor)),
    decision_id:(if $d!=null then $ids[$d] else null end),
    decision:(if $d==null then null elif $ids[$d]==1 then "stop"
      elif $ids[$d:$d+3]==[2997,1541,435] then "job"
      elif $ids[$d:$d+3]==[617,2097,315] then "home"
      elif $ids[$d]==null then "no_read" else "other" end),
    units:$units};
def score($ref):
  . as $raw |
  check(.exit==0 and .record.schema=="uor-r4.uor-chat-discrete-script/1" and
    .record.artifact_sha256==$artifact and .record.tokenizer_sha256==$codec and
    .record.protocol=="uor-r4.literal-role-dialogue/2" and .record.requested_turns==2 and
    (.record.turns|length|.==1 or .==2); "ordinary raw record invalid") |
  [.record.turns[]|read_turn] as $turns |
  $turns[0] as $early | $turns[1] as $late |
  ($early.payload.prompt_ids+$early.payload.reply_ids) as $history | ($history|length) as $base |
  check([$turns[].payload.user]==$ref.turns[:($turns|length)] and
    ($ref.first_prompt==null or $early.payload.prompt_ids==$ref.first_prompt) and
    (($late!=null)==($early.payload.stop=="eos")) and
    ($raw.record.completed_turns==([$turns[]|select(.payload.stop=="eos")]|length)) and
    ($late==null or ($late.payload.prompt_ids[:$base]==$history and
      ($ref.second_suffix==null or $late.payload.prompt_ids[$base:]==$ref.second_suffix)));
     "ordinary raw history or user framing invalid") |
  ($late.role.routing // {}) as $routing |
  ($routing.learned_admission==true and $routing.admitted==false and
    $late.role.fallback and $late.role.steps==[]) as $reject |
  {id:$ref.id, label:$ref.admission, kind:$ref.kind, family:$ref.family,
   pair:$ref.pair, role_pair:$ref.role_pair, admission_pair:$ref.admission_pair,
   completion:$ref.completion, target:($ref.expected|length>0),
   reached:($late!=null), take:($late.take==true), reject:$reject,
   explicit:($reject and $routing.admission.target==0),
   no_match:($reject and $routing.admission==null), selected:$routing.admission,
   no_source:($late.role!=null and $late.role.instruction==null),
   role_steps:($late.role.steps|length), retry:($late.retry==true),
   early:$early.payload, later:$late.payload,
   first:(if $late!=null then lane($ref;$late;$base;$late.first) else null end),
   returned:(if $late!=null then lane($ref;$late;$base;$late.reads) else null end),
   unreached:(if $late==null and $ref.expected!=[] then
    {offset:0,expected:$ref.expected[0],actual:null,reason:"unreached"} else null end),
   visible:($late!=null and $ref.expected_text!=null and $late.payload.reply_text==$ref.expected_text)};

($ref[0]|by_id) as $refs | ($raw|by_id) as $captures |
check(($refs|keys)==($captures|keys); "raw and frozen ID enrollments disagree") |
[$captures[] | .id as $id | try score($refs[$id]) catch error($id+": "+.)]
