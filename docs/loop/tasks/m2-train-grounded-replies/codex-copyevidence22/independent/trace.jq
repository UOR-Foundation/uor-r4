def require($ok; $why): if $ok then . else error($why) end;
def word($value): $value // 4294967295;
def pass($id; $wire; $ref; $n):
  . as $pass | $wire.prompt as $prompt | ($prompt|length) as $start |
  ($prompt + .reply) as $tape |
  ($id + " pass " + ($n|tostring) + " ") as $ctx |
  require(.retry_policy == "selective" and .empty_read == ($n == 1) and
    .reply == [.steps[].emitted] and .reply != [] and (.reply[:-1]|all(. != 1)) and
    (if .terminal == "eos" then .reply[-1] == 1 and .exhaustion == null
     elif .terminal == "cap" then .reply[-1] != 1 and (.reply|length) == 48 and .exhaustion == null
     else .terminal == "exhausted" and .reply[-1] != 1 and .exhaustion != null end);
     $ctx + "physical terminal or pass mode") |
  require(all(.steps|to_entries[]; .key as $i | .value |
    .index == $i and .raw[0] == .kind and .raw[14] == word(.cursor) and
    .raw[16:21] == .entry and .raw[21:23] == [word(.source),.emitted] and
    .incoming_cursor == (if $i == 0 then null else $pass.steps[$i-1].source end) and
    (.source == null or (.source >= 0 and .source < $start+$i and $tape[.source] == .emitted)) and
    (if .proposal_raw == null then .stock_source == null and .stock_token == null
     else .proposal_raw[14] == word(.lookup_cursor) and
       .proposal_raw[21:23] == [word(.stock_source),.stock_token] and
       (.stock_source == null or
        (.stock_source >= 0 and .stock_source < $start+$i and $tape[.stock_source] == .stock_token)) end));
    $ctx + "raw read, proposal, or integer cursor") |
  if .exhaustion != null then
    require(.exhaustion.index == (.steps|length) and
      .exhaustion.incoming_cursor == .steps[-1].source;
      $ctx + "exhaustion cursor")
  else . end |
  [.miss_events | to_entries[] | {ordinal:.key} + .value] as $misses |
  [$misses[]|select(.resolution=="unresolved")|.ordinal] as $unresolved |
  require(.unresolved_missed == ($unresolved != []) and .discarded == ($n == 0 and $unresolved != []);
    $ctx + "retry from unresolved events") |
  if $arm == "prior" then require(.copy_evidence == null; $ctx + "new observation in predecessor")
  else require(.copy_evidence.policy == $arm and
       .copy_evidence.retry_event_ordinals == $unresolved;
       $ctx + "new observation policy or retry ordinals") end |
  ($wire.job_entry_start // -1) as $entry |
  (first(range($entry; $start) as $k | select($prompt[$k] == 16)|$k) // -1) as $period |
  [$pass.steps[]|select(.action == "job_value_user")] as $entry_steps |
  require(($entry_steps|length) <= 1; $ctx + "ambiguous job entry") |
  ($entry_steps[0] // null) as $entry_step |
  (.job_copy // null) as $copy |
  if $entry_step != null then
    require($entry >= 2 and $period > $entry and
      $prompt[$entry-2:$entry] == [1541,435] and
      $entry_step.source == $entry and $entry_step.attempt_source == $entry and
      $entry_step.kind == 6 and $entry_step.entry == [3,0,0,0,0] and
      $pass.steps[$entry_step.index-1].action == "job_is_successor" and
      $entry_step.lookup_cursor == $entry_step.incoming_cursor and
      $entry_step.incoming_cursor == $pass.steps[$entry_step.index-1].source and
      $pass.job_value.event.emitted_step == $entry_step;
      $ctx + "value-entry lineage")
  else . end |
  (if $entry_step == null then false else
    $entry_step.index as $i |
    $pass.steps[$i-1] as $is |
    $pass.steps[$i-2] as $job |
    ($pass.reply[:3] == [2997,1541,435] and
     $pass.reply[$i-4:$i] == [16,2997,1541,435] and
     $job.raw[16:23] == [2,7,0,0,0,$start+1,1541] and
     $is.raw[16:23] == [3,0,0,0,0,$start+2,435] and
     $is.kind == 5 and $is.lookup_cursor == $start+1 and
     $is.incoming_cursor == $start+1 and $is.attempt_source == $start+2 and
     $entry_step.incoming_cursor == $start+2 and
     $pass.form_order.event.assistant_address == $start+1 and
     $pass.form_order.event.assistant_sentence == [$start,$start+4+$period-$entry] and
     ($start + 3 < $start + $i) and
     all(range($entry;$period+1); . as $address |
       $pass.steps[$address-$entry+3] as $s |
       $s.source == $address and $s.attempt_source == $address and
       $s.action == (if $address == $entry then "entry_latch" else "continue" end) and
       ($address == $entry or ($s.incoming_cursor == $address-1 and $s.lookup_cursor == $address-1))))
   end) as $entry_proved |
  if $copy != null then
    require($entry_step != null and $copy.arm_index == $entry_step.index+1 and
      $copy.first_source == $entry and $copy.period_source == $period and
      ($copy.reads|map(.source)) == [range($entry+1;$entry+1+($copy.reads|length))] and
      ($copy.reads|length) <= $period-$entry and
      (if ($copy.reads|length) == $period-$entry then
         $copy.release == {index:($entry_step.index+$period-$entry),source:$period,token:16}
       else $copy.release == null end) and
      all($copy.reads[]; . as $read | $pass.steps[$read.index] as $step |
        $read.index == $entry_step.index+$read.source-$entry and
        $step.action == (if $read.source == $entry+1 then "job_value_advance" else "job_value_copy" end) and
        $step.kind == (if $read.source == $entry+1 then 7 else 8 end) and
        $step.source == $read.source and $step.emitted == $read.token and
        $step.entry == $read.entry and $step.entry == [3,0,0,0,0] and
        $step.incoming_cursor == $read.source-1 and $step.lookup_cursor == $step.incoming_cursor and
        $step.attempt_source == $read.source);
      $ctx + "contiguous advance or release provenance")
  else . end |
  {terminal,discarded, reply,
    exact:(.terminal == "eos" and .reply == $ref.gold),
    first_wrong:(first(range(0; ([($ref.gold|length),(.reply|length)] | max)) as $i |
      select($pass.reply[$i] != $ref.gold[$i]) |
      {index:$i,expected:$ref.gold[$i],actual:$pass.reply[$i],action:$pass.steps[$i].action,
       source:$pass.steps[$i].source,form:($pass.steps[$i].form // $pass.exhaustion.form)})
      // null),
    unresolved:$unresolved,
    miss_events:[$misses[] | . as $miss | $pass.steps[.index] as $step |
      (.dependency.anchor) as $anchor |
      {ordinal,index,form,form_index,tier,rank,slot,entry,resolution,history,tail,empty,
       right,wrong,dependency,action:$step.action,
       anchored:($anchor!=null and .dependency.start==$start and .dependency.floor<=$anchor and
         $anchor == ($start-1-.entry[1]) and .dependency.anchor_token==$prompt[$anchor] and
         .dependency.preceding_token==$prompt[$anchor-1] and .dependency.reach==.entry[2] and
         .dependency.before==.entry[4] and .dependency.wide==false),
       linked:(.decision.raw == $step.raw and .decision.proposal_raw == $step.proposal_raw and
         .decision.action == $step.action and .decision.incoming_cursor == $step.incoming_cursor and
         .decision.lookup_cursor == $step.lookup_cursor and .decision.attempt_source == $step.attempt_source and
         .decision.expected_copy == null),
       winner:.decision.witness}],
    entry:(if $entry_proved then $entry_step|{index,source,token:.emitted,incoming_cursor,
      rival:($start+3),rival_token:$tape[$start+3],proposal:.proposal_raw,period:$period} else null end),
    advance:[if $entry_proved and ($copy.release != null) then
      $copy.reads[] | $pass.steps[.index] | {index,source,token:.emitted,incoming_cursor,proposal:.proposal_raw}
      else empty end],
    observation:.copy_evidence};
def native:
  {id,prompt,route:.baseline.form_route,
    passes:[.baseline.passes[]|del(.copy_evidence,.discarded,.unresolved_missed,.miss_events[].resolution)]};
def check_row($wire; $ref):
  . as $row | .baseline as $returned |
  require($wire != null and $ref != null and .prompt == $wire.prompt;
    .id + " physical input or gold missing") |
  [ $returned.passes | to_entries[] | .key as $n | .value | pass($row.id;$wire;$ref;$n) ] as $passes |
  require(($passes|length) == (if $passes[0].discarded then 2 else 1 end) and
    $returned.empty_read_retry == $passes[0].discarded and ($passes[-1].discarded|not) and
    $returned.reply == $returned.passes[-1].reply and $returned.steps == $returned.passes[-1].steps;
    .id + " returned reply is not the retained physical pass") |
  ([{tag:"score", value:{id,ending:$ref.ending,intent:$ref.intent,pair:$ref.pair,passes:$passes}}]
  + (if $arm == "prior" or $arm == "baseline" then
      [{tag:"prior", value:del(.baseline.passes[].copy_evidence)}] else [] end)
  + (native | . as $physical |
      [.passes|to_entries[]| {tag:(if .key == 0 then "first" else "retry" end),
        value:{id:$physical.id,prompt:$physical.prompt,route:$physical.route,pass:.value}}])
  )[];
INDEX($wire[0].rows[]; .id) as $wires |
INDEX($gold[0][]; .id) as $refs |
require(length == ($wires|length) and length == ($refs|length) and
  (map(.id)|unique|length) == length; "raw or input panel coverage") |
sort_by(.id)[] | .id as $id | check_row($wires[$id];$refs[$id])
