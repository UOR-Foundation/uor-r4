include "raw";

def role_at($ids; $offset):
  if $offset == null or $ids[$offset] == null then "no_read"
  elif $ids[$offset] == 1 then "stop"
  elif $ids[$offset:$offset+3] == [2997,1541,435] then "job"
  elif $ids[$offset:$offset+3] == [617,2097,315] then "home"
  else "other" end;

def true_third($lane):
  if $lane == null then null
  elif any($lane.read[]; .kind != null) then
    first($lane.read | to_entries[] | select(.value.completed == 3 and
          .value.kind == 4 and .value.next == null and .value.token == 16) | .key + 1) // null
  else
    ([$lane.ids | to_entries[] | select(.value == 16) | .key + 1][2] // null)
  end;

def distance($left; $right):
  [range(0;32) as $i | ($left[$i] - $right[$i] | fabs)] | add;

def action_label($action):
  if $action == [1,2997,0] then "job"
  elif $action == [1,617,0] then "home"
  elif $action == [3,0,0] then "stop"
  else error("unexpected TRAIN boundary action") end;

def neighbors($instruction; $boundary; $expected):
  if $instruction == null then null else
    [$train[0].map[] | {wording, first_role, horizon,
      distance: distance($instruction; .key),
      action: ((if $boundary == "opening" then .opening_action else .third_action end) | action_label(.))}]
    | (map(.distance)|min) as $distance
    | {distance:$distance, nearest:map(select(.distance == $distance)),
       nearest_expected: (map(select(.action == $expected) | .distance) | min),
       nearest_other: (map(select(.action != $expected) | .distance) | min)}
  end;

def first_error($ref; $lane; $base):
  if $lane == null then {boundary:"second_turn_absent", offset:null} else
    first(range(0; ($ref.expected | length)) as $i |
      ($lane.read[$i]) as $read |
      (first($ref.units[] | select(.output_start <= $i and
            .output_start + (.opener | length) + (.body | length) > $i)) // null) as $unit |
      (if $unit == null then null else $i - $unit.output_start - ($unit.opener | length) end) as $body |
      (if $body == null or $body < 0 then null else $base + $unit.source_start + $body end) as $source |
      if $read.token != $ref.expected[$i] or ($source != null and $read.source != $source) then
        {offset:$i, expected_token:$ref.expected[$i], actual_token:$read.token,
         expected_source:$source, actual_source:$read.source, kind:$read.kind,
         boundary:(if $i == $ref.decision_offset and $read.token != $ref.expected[$i] then "third_action"
                   elif $unit == null then "eos"
                   elif $i < 3 then "first_role_opening"
                   elif $body < 0 then "later_role_opening"
                   elif $body == 0 then "physical_source_entry"
                   else "physical_source_advance" end),
         problem:(if $read.token == null then "no_read"
                  elif $read.token != $ref.expected[$i] then "wrong_token"
                  else "wrong_source" end)}
      else empty end) // null
  end;

def diagnose($ref; $later; $lane; $base):
  ($later.role_action_trace) as $trace |
  ($trace.instruction) as $instruction |
  ($ref.requested_order | split("-")[0]) as $want_open |
  true_third($lane) as $actual_third |
  ($ref.decision_offset) as $target_third |
  ($actual_third != null and $actual_third == $target_third and
   $lane.ids[:$target_third] == $ref.expected[:$target_third]) as $aligned |
  first_error($ref;$lane;$base) as $first_error |
  (if $actual_third == null then false
   elif $trace != null and $trace.fallback == false then true
   else $lane.read[$actual_third-1].cursor.transition == "released" end) as $release |
  {opening: {expected:$want_open, actual:role_at($lane.ids;0), tokens:$lane.ids[:3],
             match_distance:$trace.steps[0].match_distance,
             action:($trace.steps[0].candidate.action // null), votes:$trace.steps[0].votes,
             neighbors:neighbors($instruction;"opening";$want_open)},
   third: {expected:$ref.completion, actual_offset:$actual_third, target_offset:$target_third,
           actual:role_at($lane.ids;$actual_third),
           at_target_offset:role_at($lane.ids;$target_third),
           target_offset_token_match:($target_third != null and $lane.ids[$target_third] == $ref.expected[$target_third]),
           actual_reached:($actual_third != null), target_reached:$aligned,
           verified_release:$release,
           target_reached_with_sources:($aligned and $release and
              ($first_error == null or $first_error.offset >= $target_third)),
           correct:($aligned and role_at($lane.ids;$actual_third) == $ref.completion),
           match_distance:(if $actual_third == null then null else $trace.steps[$actual_third].match_distance end),
           action:(if $actual_third == null then null else $trace.steps[$actual_third].candidate.action end),
           votes:(if $actual_third == null then null else $trace.steps[$actual_third].votes end),
           neighbors:neighbors($instruction;"third";$ref.completion)},
   first_causal_error:$first_error,
   exact:($lane.stop == "eos" and $lane.ids == $ref.expected)};

INDEX($reference[0][]; .id) as $refs |
require(($raw | length) == ($refs | length) and ($raw | map(.id) | unique | length) == ($refs | length);
        "captured rows do not match frozen reference IDs") |
[$raw[] | . as $row | $refs[$row.id] as $ref |
 require($row.exit == 0 and $ref != null; "failed or unregistered captured row") |
 $row.record.turns[0] as $first |
 $row.record.turns[1] as $later |
 require([$row.record.turns[].user] == $ref.turns[:($row.record.turns|length)] and
         ($ref.first_prompt == null or $first.prompt_ids == $ref.first_prompt); "frozen prompt mismatch") |
 (($first.prompt_ids | length) + ($first.reply_ids | length)) as $base |
 require($later == null or ($later.prompt_ids[:$base] == ($first.prompt_ids + $first.reply_ids) and
         ($ref.second_suffix == null or $later.prompt_ids[$base:] == $ref.second_suffix)); "generated history mismatch") |
 (if $later == null then null else $later | lanes(.) end) as $lanes |
 {arm:$arm, cohort:$group, mode:$lanes.mode, id:$row.id,
  wording:$ref.wording, horizon:$ref.horizon, pair:$ref.pair, role_pair:$ref.role_pair,
  requested_order:$ref.requested_order, declaration_order:$ref.order, fact:$ref.fact,
  second_turn_reached:($later != null),
  key:$later.role_action_trace.instruction,
  first:diagnose($ref;$later;$lanes.first;$base),
  returned:diagnose($ref;$later;$lanes.returned;$base)}]
