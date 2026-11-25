def require($ok; $context): if $ok then . else error($context) end;
def ids: map(.words[22]);
def address: if .words[21] == 4294967295 then null else .words[21] end;
def actual_copy:
  . as $step |
  if ($step|address) != null then $step|address
  elif [2,3] | index($step.words[0]) then
    ($step.ladder.rows // [] | map(.row)) as $rows |
    ($rows | map(.output | select(. != null)) | first) as $prediction |
    ($rows | map(.trust | select(. != null and . != [0,0])) | first) as $judge |
    if $step.ladder.copy.token == $step.words[22] and $step.ladder.token == $step.words[22]
      and ($prediction == null or ($prediction != $step.words[22] and $judge[0] > $judge[1]))
    then $step.ladder.copy.source else null end
  else null end;
def eos_offsets: [to_entries[] | select(.value == 1) | .key];
def termination:
  (eos_offsets) as $end | length as $n |
  if $end == [$n - 1] then "eos"
  elif ($end | length) > 0 then "malformed_eos"
  elif $n == 48 then "max_tokens"
  else "reader_exhausted" end;

def first_mismatch($gold; $actual; $stop; $pieces):
  ([range(0; ([($gold|length), ($actual|length)] | max)) | select($gold[.] != $actual[.])] | first) as $at |
  if $at == null and $stop == "eos" then null
  elif $at == null then {offset:($gold|length),expected:null,actual:null,reason:"termination"}
  else {offset:$at, expected:$gold[$at], actual:$actual[$at],
    expected_piece:(if $gold[$at] == null then null else $pieces[($gold[$at]|tostring)] end),
    actual_piece:(if $actual[$at] == null then null else $pieces[($actual[$at]|tostring)] end),
    reason:(if $actual[$at] == null then "missing" elif $gold[$at] == null then "extra"
      elif $actual[$at] == 1 then "early_eos" else "token" end)} end;

def traced_moves($steps; $checkpoint; $prompt; $base):
  [$steps | to_entries[] | .key as $offset | .value as $step |
   ($step.home_entry) as $entry | ($step.retained_opening) as $opening |
   select($entry != null or $opening != null) |
   require($step.effective_read.token == $step.words[22] and $step.effective_read.source == ($step|address);
     "effective read disagrees with emitted token or source") |
   require(($entry.decision != "admitted") or $entry.proposed == $step.effective_read;
     "admitted proposal differs from actual read") |
   require(($entry.decision != "refused") or $entry.fallback == $step.effective_read;
     "refused entry differs from its logged native fallback") |
   require(($entry.rival == null) or ($entry.rival.source >= $base
     and $entry.rival.source != $entry.expected
     and $prompt[$entry.rival.source] == $entry.candidate.token
     and $entry.rival.successor_source == $entry.rival.source+1
     and $prompt[$entry.rival.successor_source] == $entry.rival.successor
     and $prompt[$entry.expected+1] != $entry.rival.successor);
     "equal-ID rival receipt disagrees with the current user tape") |
   require(($opening.action != "replayed") or ($opening.read == $step.effective_read
     and $opening.read == $checkpoint.opening[$opening.index].read
     and $opening.before == $checkpoint.opening[$opening.index].before);
     "replayed opening differs from actual read or captured provenance") |
   {offset:$offset,actual:$step.effective_read,entry:$entry,replay:$opening,
    same_live_history:(if $opening == null then null else
      $checkpoint.opening[$opening.index].history == $opening.history end)}];

def valid_checkpoint($checkpoint; $first; $tape; $base):
  if $checkpoint == null then true else
    ($checkpoint.prefix|length) as $offset |
    ($checkpoint.opening|length) == 3
    and $checkpoint.source >= $base and $checkpoint.period < ($tape|length)
    and $checkpoint.source < $checkpoint.period
    and $checkpoint.prefix == ($first[:$offset]|ids)
    and ($first[$offset-1]|address) == $checkpoint.period
    and $first[$offset-1].ordinary_cursor.transition == "released"
    and all(range(0;3); . as $index |
      $checkpoint.opening[$index] as $witness |
      $first[$offset+$index] as $step |
      $witness.read == $step.effective_read
      and $witness.before == (if $step.words[14] == 4294967295 then null else $step.words[14] end))
  end;

def provenance($unit; $prompt; $base; $steps; $gold):
  ($unit.output_start + ($unit.opener|length)) as $entry |
  ($base + $unit.source_start) as $origin |
  ($base + $unit.source_period) as $end |
  (if $unit.rival_offset == null then null else $base + $unit.rival_offset end) as $rival |
  ($unit.body | length) as $width |
  require($origin >= $base and $end - $origin + 1 == $width
    and $prompt[$origin:($end + 1)] == $unit.body
    and [range($base; ($prompt|length)-$width+1) as $at
      | select($prompt[$at:($at+$width)] == $unit.body) | $at] == [$origin]
    and $gold[$entry:($entry + $width)] == $unit.body; "invalid original fact coordinates") |
  require($rival == null or ($rival >= $base and $rival != $origin
    and $prompt[$rival] == $unit.body[0] and $prompt[$rival+1] == $unit.rival_next_id
    and $prompt[$rival+1] != $unit.body[1]); "invalid equal-ID rival coordinates") |
  [range(0; $width) as $i | ($steps[$entry+$i] | actual_copy) as $source |
    {at:($entry+$i), expected_source:($origin+$i), source:$source,
     named_source:($steps[$entry+$i] | address),
     id:$steps[$entry+$i].words[22], expected_id:$unit.body[$i],
   source_id:(if $source == null then null else ($prompt + ($steps[:($entry+$i)]|ids))[$source] end),
     cursor:$steps[$entry+$i].ordinary_cursor.transition}] as $read |
  ($read[0]) as $first |
  {role:$unit.role, entry:$entry, expected_source:$origin, expected_period:$end,
   prefix: (($steps | ids)[:$entry] == $gold[:$entry]),
   entry_from_source:($first.source == $origin and $first.id == $first.expected_id),
   named_entry:($first.named_source == $origin and $first.id == $first.expected_id),
   through_period:all($read[]; .source == .expected_source and .id == .expected_id and .source_id == .expected_id),
   named_through_period:all($read[]; .named_source == .expected_source and .id == .expected_id and .source_id == .expected_id),
   equal_id_wrong_address:($first.source != null and $first.source != $origin and $first.id == $first.expected_id and $first.source_id == $first.expected_id),
   rival:$rival, rival_next:(if $rival == null then null else $prompt[$rival+1] end),
   used_rival:($rival != null and $first.source == $rival and $first.id == $first.expected_id),
   entry_event:$steps[$entry].home_entry, exit_cursor:$read[-1].cursor, reads:$read};

def attempt($ref; $turn; $base; $steps; $pieces; $checkpoint):
  ($steps | ids) as $actual |
  (if $turn == null then "unreached" else $actual | termination end) as $stop |
  ($ref.decision_offset) as $boundary |
  (first_mismatch($ref.expected; $actual; $stop; $pieces)
    | if $turn == null then .reason = "unreached" else . end) as $mismatch |
  [$ref.units[]? | select($turn != null) | provenance(.; $turn.prompt_ids; $base; $steps; $ref.expected)] as $locations |
  {ids:$actual, steps:($steps|length), stop:$stop, exact:($mismatch == null), first_wrong:$mismatch,
   eos_offsets:($actual|eos_offsets), units:$locations,
   boundary:(if $boundary == null then null else
     {offset:$boundary, prefix_exact:($actual[:$boundary] == $ref.expected[:$boundary]),
      expected:$ref.expected[$boundary], actual:$actual[$boundary]}
     end),
   events:traced_moves($steps; $checkpoint; $turn.prompt_ids; $base)};

def turn_raw_valid:
  . as $turn | .question_reader_trace as $trace |
  ($trace.first|type == "array") and ($trace.retry == null or ($trace.retry|type == "array"))
  and ([$trace.first,$trace.retry] | map(select(. != null))
       | all(.[]; length <= 48 and all(.[]; (.words[22]|type == "number") and (.words[21]|type == "number"))))
  and (($trace.retry // $trace.first) | ids) == $turn.reply_ids
  and ($turn.reply_ids | termination) == $turn.stop;

def case_audit($ref; $raw; $pieces):
  ($raw.record.turns // []) as $turns | $turns[1] as $turn | $turns[0] as $prior |
  ($prior.prompt_ids + $prior.reply_ids) as $history | ($history|length) as $base |
  require($ref.expected != [] and ($ref.expected|termination) == "eos"; "invalid frozen target " + $ref.id) |
  require(if $raw.exit == 0 then
      ($turns|length) >= 1 and ($turns|length) <= 2 and all($turns[]; turn_raw_valid)
      and [$turns[].user] == $ref.turns[:($turns|length)]
      and ($ref.first_prompt == null or $prior.prompt_ids == $ref.first_prompt)
      and (($raw.record.completed_turns // 0) == ([$turns[]|select(.stop == "eos")]|length))
      and (if $turn != null then
        $prior.stop == "eos" and $turn.prompt_ids[:$base] == $history
        and ($ref.second_suffix == null or $turn.prompt_ids[$base:] == $ref.second_suffix)
      else $prior.stop != "eos" end)
    else $raw.record == null end; "invalid actual transcript or retained trace " + $ref.id) |
  ($turn.question_reader_trace) as $trace |
  ($trace.home_handoff.checkpoint) as $checkpoint |
  require(valid_checkpoint($checkpoint; $trace.first; $turn.prompt_ids; $base); "checkpoint differs from witnessed original release " + $ref.id) |
  (attempt($ref; $turn; $base; ($trace.first // []); $pieces; $checkpoint)) as $first |
  (attempt($ref; $turn; $base; ($trace.retry // $trace.first // []); $pieces; $checkpoint)) as $retained |
  {id:$ref.id,pair:$ref.pair,completion:($ref.completion // $ref.role),horizon:$ref.horizon,
   exit:$raw.exit,reached:($turn != null), retry:($trace.retry != null), history:($prior.reply_ids // []),
   first:$first,retained:$retained,
   true_first_job_stop_opportunity:($ref.completion == "stop" and $ref.horizon == 1
     and $first.boundary.prefix_exact and $first.boundary.actual == 1 and $first.stop == "eos"),
   true_first_job_stop_with_physical_release:($ref.completion == "stop" and $ref.horizon == 1
     and $first.boundary.prefix_exact and $first.boundary.actual == 1 and $first.stop == "eos"
     and $first.units[0].through_period and $first.units[0].exit_cursor == "released"),
   true_first_job_stop_overwritten:($ref.completion == "stop" and $ref.horizon == 1
     and $first.exact and ($retained.exact | not)),
   checkpoint:$checkpoint};

def pair_audit:
  map(select(.pair != null)) | group_by(.pair) | map(
    map(select(.completion == "stop")) as $stop |
    map(select(.completion == "continue")) as $continue |
    require(length == 2 and ($stop|length) == 1 and ($continue|length) == 1; "bad stop/continue pair") |
    {pair:.[0].pair,horizon:.[0].horizon,
     first:($stop[0].first.exact and $continue[0].first.exact and $stop[0].first.ids != $continue[0].first.ids),
     retained:($stop[0].retained.exact and $continue[0].retained.exact and $stop[0].retained.ids != $continue[0].retained.ids)});

($codec[0] | (.model.vocab | to_entries | map({key:(.value|tostring),value:.key})) +
  ([.added_tokens[]? | {key:(.id|tostring),value:.content}]) | from_entries) as $pieces |
$ref[0] as $gold |
($raw | INDEX(.id)) as $observed |
require(($gold|map(.id)|sort) == ($observed|keys|sort) and ($gold|length) == ($raw|length);
  "missing, repeated or unregistered case IDs") |
[$gold[] | case_audit(.; $observed[.id]; $pieces)] as $cases |
{cases:$cases, pairs:(if $paired then $cases|pair_audit else [] end)}
