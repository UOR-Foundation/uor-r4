def address($step):
  $step.words[21] | if type=="number" and .<4294967295 then . else null end;
def stop($ids):
  if $ids[-1]==1 then "eos" elif ($ids|length)==48 then "max_tokens" else "reader_exhausted" end;

def indexed($rows; $refs):
  if ($rows|map(.id)|sort)!=($refs|map(.id)|sort) then error("abstention row coverage mismatch")
  else $rows|INDEX(.id) end;

def check($ref; $raw):
  if $raw.exit!=0 then
    if $raw.record==null then true else error("nonzero exit with record: "+$ref.id) end
  else
    $raw.record as $r | $r.turns as $turns |
    if $r.schema=="uor-r4.uor-chat-discrete-script/1" and
       $r.artifact_sha256=="2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302" and
       $r.tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
       $r.question_reader_sha256=="9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b" and
       $r.protocol=="uor-r4.literal-role-dialogue/2" and $r.requested_turns==2 and
       ($turns|length>=1 and length<=2) and
       ([$turns[].user]==$ref.turns[:($turns|length)]) and
       ([$turns[]|select(.stop=="eos")]|length)==$r.completed_turns and
       all($turns[];
          (.reply_ids | length<=48) and .stop==stop(.reply_ids) and
          (if .stop=="eos" then (.reply_ids[:-1]|index(1)==null)
           else (.reply_ids|index(1)==null) end) and
          (.question_reader_trace.first|type)=="array" and
          ((.question_reader_trace.retry // .question_reader_trace.first)|map(.words[22]))==.reply_ids) and
       $turns[0].prompt_ids==$ref.first_prompt and
       (if ($turns|length)==2 then
         $turns[0].stop=="eos" and
         $turns[1].prompt_ids==($turns[0].prompt_ids+$turns[0].reply_ids+$ref.second_suffix)
        else $turns[0].stop!="eos" end)
    then true else error("invalid abstention transcript: "+$ref.id) end
  end;

def measure($ref; $turn; $steps):
  ($ref.boundary_prefix|length) as $next_offset |
  ($ref.units[1]) as $home |
  ($turn.prompt_ids|length)-($ref.second_suffix|length) as $base |
  ($home.source_start + $base) as $value_address |
  ($home.source_period + $base) as $period_address |
  ($home.output_start + ($home.opener|length)) as $value_offset |
  [$steps[].words[22]] as $ids |
  $steps[$next_offset-1] as $period |
  $steps[$next_offset] as $next |
  $next.home_release_action as $event |
  ($turn!=null and $ids[:$next_offset]==$ref.boundary_prefix and
   ([$steps[$value_offset:$next_offset][]|address(.)]==[range($value_address;$period_address+1)]) and
   $turn.prompt_ids[$value_address:($period_address+1)]==$home.body and
   $period.ordinary_cursor.transition=="released" and $period.ordinary_cursor.source==$period_address) as $eligible |
  {ids:$ids,steps:($ids|length),stop:(if $turn==null then "unreached" else stop($ids) end),
   eligible:$eligible,release_offset:($next_offset-1),action_offset:$next_offset,
   preceding_ids_match:($ids[:$next_offset]==$ref.boundary_prefix),
   physical_release:{expected_home_address:$period_address,period_token:$period.words[22],
    period_address:address($period),cursor:$period.ordinary_cursor},
   event:$event,
   event_witness_correct:(if $event==null then null else
     ($eligible and $event.release.home.origin.source==$value_address and
      $event.release.home.origin.period==$period_address and
      $event.release.home.generated_period==(($turn.prompt_ids|length)+$next_offset-1))
    end),
   next_emission:{id:$next.words[22],address:address($next),effective_read:$next.effective_read},
   abstained:($eligible and $event.decision=="abstained" and $event.action==null and $event.selected==null),
   wrong_action_selected:($eligible and $event.decision=="selected"),
   missing_decision:($eligible and $event==null)};

def attempts($ref; $raw):
  if check($ref;$raw)|not then error("cannot grade "+$ref.id) else . end |
  $raw.record.turns[1] as $turn |
  $turn.question_reader_trace as $trace |
  {exit:$raw.exit, reached:($turn!=null), retried:($trace.retry!=null),
   previous_reply:$raw.record.turns[0].reply_ids,
   first:measure($ref;$turn;($trace.first // [])),
   returned:measure($ref;$turn;($trace.retry // $trace.first // []))};

def comparison($measured; $native):
  $measured + {fallback_matches_native_step:(if $native==null or ($measured.abstained|not) then null
    else $native.eligible and $measured.next_emission==$native.next_emission end),
   full_attempt_matches_native:(if $native==null then null
    else $measured.ids==$native.ids and $measured.stop==$native.stop end)};

def n(test): map(select(test))|length;
def summary($key):
  map(.[$key]) |
  {eligible:n(.eligible),no_physical_release:n(.eligible|not),
   abstained:n(.abstained),wrong_action_selected:n(.wrong_action_selected),
   missing_decision:n(.missing_decision),
   observed_events_without_correct_witness:n(.event_witness_correct==false),
   fallback_matches_native_step:n(.fallback_matches_native_step==true),
   fallback_differs_from_native_step:n(.fallback_matches_native_step==false),
   full_attempt_matches_native:n(.full_attempt_matches_native==true)};
def cut:
  {issued:length,reached:n(.reached),retried:n(.retried),
   first:summary("first"),returned:summary("returned")};

if $emit_summary then
  $raw[0] | {overall:cut,
    by_scope:(group_by(.scope)|map({scope:.[0].scope}+cut)),
    by_wording:(group_by(.wording)|map({wording:.[0].wording}+cut))}
else
  $reference[0] as $refs |
  indexed($raw;$refs) as $by_id |
  (if ($baseline|length)>0 then indexed($baseline;$refs) else {} end) as $native |
  [ $refs[] as $ref |
    attempts($ref;$by_id[$ref.id]) as $measured |
    (if $native[$ref.id]!=null then attempts($ref;$native[$ref.id]) else null end) as $control |
    $measured + {id:$ref.id,fact:$ref.fact,wording:$ref.wording,scope:$ref.scope,
      expected_abstention:true,
      first:comparison($measured.first;$control.first),
      returned:comparison($measured.returned;$control.returned)} ]
end
