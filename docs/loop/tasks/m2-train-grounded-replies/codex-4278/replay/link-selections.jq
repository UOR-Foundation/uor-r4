def insist($ok; $why): if $ok then . else error($why) end;
def choice_code: if .=="supplied" then 0 elif .=="chosen" then 1
  elif .=="tied" then 2 elif .=="no_witness" then 3 else error("unknown selection status") end;
def missing: 4294967295;

# Order and representation match fit/src/replay.rs::run_row. This also
# checks the serialization link from the per-row JSON to the CUDA words.
def fit_words:
  .[] |
  (.native.selections[] |
    (.status | choice_code),
    (.distance // missing),
    (if .margin==null then missing else .distance+.margin end),
    (.witnesses[] | (.tokens.start // missing), (.tokens.end // missing))),
  (.role_label // missing), (.pending_label // missing);

def fold_ok($fold; $cohort):
  ($fold | type)=="number" and $fold==($fold|floor) and
  (if $cohort=="dev" then ($fold>=0 and $fold<8) else $fold==8 end);
def origin_list($fit_arm):
  if $fit_arm=="all" then ["learned","learned","learned"]
  elif $fit_arm=="scope" then ["learned","supplied","supplied"]
  elif $fit_arm=="first_role" then ["supplied","learned","supplied"]
  elif $fit_arm=="pending" then ["supplied","supplied","learned"]
  else error("unknown fit arm") end;
def field_values: {scope,first_role,pending,fields};
def first_turn: {prompt:.prompt_ids,ids:.reply_ids,stop,text:.reply_text};
def terminal_ok:
  (.reply_ids | type)=="array" and
  ((.reply_ids[:-1] | index(1))==null) and
  if .reply_ids[-1]==1 then .stop=="eos"
  elif (.reply_ids|length)==48 then .stop=="max_tokens"
  else .stop=="reader_exhausted" and (.reply_ids|length)<48 end;
def physical_addresses($b; $fit; $trace):
  if $b.binding==null then true else
    all(["affirmed","excluded","referenced"] | to_entries[];
      .key as $i | .value as $k | $b.binding[$k] as $address |
      $address.bytes==$fit.native.scope[$k] and
      $address.tokens.start >= $trace.user_start and $address.tokens.end <= $trace.user_end and
      $address.tokens.start < $address.tokens.end and
      (if $fit.arm=="all" or $fit.arm=="scope" then
        $address==$fit.native.selections[0].witnesses[$i] else true end))
  end;
def witness_addresses($trace):
  all(.[]; (.witnesses|length)==3 and
    all(.witnesses[]; .==null or
      (.bytes.start>=0 and .bytes.end>.bytes.start and .tokens.start >= $trace.user_start and
       .tokens.end <= $trace.user_end and .tokens.end>.tokens.start)));
def disposition($fit; $bound; $trace):
  $bound.status as $status |
  (if $status=="take" then
    $fit.native.scope!=null and $fit.native.first_role!=null and $bound.binding.polarity=="affirmed" and
    ($fit.scope_take!=false) and $bound.original_first_copy!=null and
    (if ($trace.steps|length)==0 then $trace.fallback else ($trace.fallback|not) end)
  elif $status=="defer" then
    $fit.native.scope!=null and $bound.binding.polarity=="excluded" and ($fit.scope_take!=true) and
    $trace.fallback and $trace.steps==[]
  elif $status=="native_fallback" then
    $fit.arm=="all" and ($fit.native.structurally_present|not) and $bound.binding==null
  elif (["unresolved_fields","source_unavailable","invalid_binding","ambiguous_binding","incompatible_writer"]|index($status))!=null then
    $trace.fallback and $trace.steps==[]
  else false end) and
  (if $bound.binding!=null and ($fit.arm=="all" or $fit.arm=="scope") then
    ($fit.scope_take==($bound.binding.polarity=="affirmed"))
   else true end);

def link_row($ordinary; $ref; $model; $fit; $arm; $fit_arm; $cohort):
  $ordinary.id as $id | $ordinary.record as $run | $run.turns[0] as $first |
  $run.turns[1] as $second | $second.role_action_trace as $trace |
  $trace.bound_instruction as $bound |
  null |
  insist($ordinary.exit==0 and $run.schema=="uor-r4.uor-chat-discrete-script/1" and
    $run.protocol=="uor-r4.literal-role-dialogue/2" and $run.requested_turns==2 and
    ($run.turns|length)==2 and $ref!=null and $fit!=null and $fit.arm==$fit_arm and
    $ref.id==$id and $fit.id==$id and $ref.fold==$fit.fold and fold_ok($ref.fold; $cohort);
    "case/fold or two-turn record differs") |
  insist($model!=null and $model.fold==$ref.fold and
    $model.excluded_families==(if $cohort=="dev" then [$ref.fold] else [] end) and
    $run.artifact_sha256==$model.sha256 and $run.role_action_sha256==$model.reader_sha256 and
    $run.tokenizer_sha256==$model.codec_sha256; "fitted artifact identity differs") |
  insist([$run.turns[].user]==$ref.turns and ($first|first_turn)==$ref.stock.earlier and
    $first.stop=="eos" and $first.reply_ids[-1]==1 and ($first|terminal_ok) and
    $second.prompt_ids==$ref.stock.prompt and
    $second.prompt_ids==($first.prompt_ids+$first.reply_ids+$ref.second_suffix) and
    $trace.user_start==(($first.prompt_ids+$first.reply_ids|length)+4) and
    $trace.user_end==(($second.prompt_ids|length)-6) and ($second|terminal_ok) and
    $run.completed_turns==(if $second.stop=="eos" then 2 else 1 end);
    "literal turns, original prompt tape or terminal status differ") |
  insist($first.role_action_trace.bound_instruction.origin=="learned" and
    $first.role_action_trace.bound_instruction.field_origins==origin_list("all") and
    $bound.origin==(if $fit_arm=="all" then "learned" else "hybrid" end) and
    $bound.field_origins==origin_list($fit_arm); "supplied control entered an unintended field or turn") |
  insist(($fit.native.selections|length)==3 and $bound.selections==$fit.native.selections and
    ($bound.selections|witness_addresses($trace)) and
    ($bound|field_values)==($fit.native|field_values) and physical_addresses($bound;$fit;$trace);
    "field selection, score, margin, value or original witness differs") |
  insist($trace.stop==$second.stop and disposition($fit;$bound;$trace);
    "selected fields contradict ordinary disposition") |
  {id:$id,fold:$ref.fold,arm:$arm,cohort:$cohort,carrier_status:$bound.status,
    terminal:$second.stop,returned_stock_reader:$trace.fallback,
    fallback_retry:($second.question_reader_trace.retry!=null),
    selected_first_fact:$bound.original_first_copy,
    emitted_first_copy:(first($trace.steps[].candidate|select(.action.kind==2)) // null),
    verified_first_copy:$bound.verified_first_copy,
    original_third_release:$bound.released_copy,writer_steps:($trace.steps|length),
    learned_scope_exact:(if $fit_arm=="all" or $fit_arm=="scope" then $fit.scope_match else null end),
    selections:$bound.selections};

def one_to_one($rows; $expected):
  ($rows|length)==$expected and ($rows|map(.id)|unique|length)==$expected;
def link($raw; $fit; $refs; $models; $arm; $fit_arm; $cohort; $expected):
  ($fit|map(select(.arm==$fit_arm))) as $held |
  insist(one_to_one($raw;$expected) and one_to_one($held;$expected) and
    one_to_one($refs;$expected) and ($models|length)==9 and ($models|map(.fold)|sort)==[range(0;9)];
    "ordinary lane, fit, panel or model fold census differs") |
  INDEX($held[];.id) as $by_fit | INDEX($refs[];.id) as $by_ref | INDEX($models[];.fold|tostring) as $by_fold |
  [$raw[] as $row | $by_ref[$row.id] as $ref |
    try link_row($row;$ref;$by_fold[$ref.fold|tostring];$by_fit[$row.id];$arm;$fit_arm;$cohort)
    catch error($arm+"/"+$cohort+"/"+$row.id+": "+.)];
