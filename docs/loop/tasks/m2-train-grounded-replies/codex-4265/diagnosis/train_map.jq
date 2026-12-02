def require($condition; $message): if $condition then . else error($message) end;
def absent: 4294967295;
def distance($left; $right): [range(0;32) as $i | ($left[$i] - $right[$i] | fabs)] | add;

def paired($field):
  group_by(.[$field]) |
  map(require(length == 2 and .[0].action != .[1].action and
              .[0].phase == .[1].phase and .[0].recent == .[1].recent;
              "invalid TRAIN opposite decision pair") |
      distance(.[0].instruction; .[1].instruction)) as $distances |
  {pairs: ($distances | length), collisions: ($distances | map(select(. == 0)) | length),
   distance_counts: ($distances | group_by(.) | map({key: (.[0] | tostring), value: length}) | from_entries)};

def nearest:
  . as $observations |
  map(. as $query | [
    $observations[] |
    select(.wording != $query.wording and .phase == $query.phase and .recent == $query.recent) |
    {same: (.action == $query.action), distance: distance(.instruction; $query.instruction)}
  ] | (map(select(.same) | .distance) | min) as $same |
      (map(select(.same | not) | .distance) | min) as $other |
      if $same == null or $other == null then "missing_alternative"
      elif $same < $other then "nearer_same"
      elif $same > $other then "nearer_other"
      else "tie" end) |
  reduce .[] as $category
    ({observations: ($observations | length), leave_out_same_wording_family: true,
      nearer_same: 0, nearer_other: 0, tie: 0, missing_alternative: 0};
     .[$category] += 1);

. as $case |
($prefit[0]) as $checked |
map(select(.opening)) as $opening |
map(select(.third)) as $third |
require(all($opening[], $third[]; .recent == [absent, absent]); "active phase at TRAIN boundary") |
($opening |
 group_by([.wording, .requested_order, .horizon]) |
 map(require(length == 16 and (map([.instruction, .directions, .instruction_text, .action]) | unique | length) == 1;
             "TRAIN key changed with fact or declaration order") |
     .[0] | {key: .instruction, wording, order: .requested_order, first_role: (.requested_order | split("-")[0]),
             horizon, directions, ending: .instruction_text, opening_action: .action} + {examples: 16})) as $map |
($map | map(. as $entry |
    ($third | map(select(.instruction == $entry.key) | .action) | unique) as $thirds |
    require(($thirds | length) == 1; "ambiguous TRAIN third-period action") |
    . + {third_action: $thirds[0]})) as $map |
{distinct_instruction_keys: ($map | map(.key) | unique | length),
 distinct_state_keys: ($case | map([.instruction, .phase, .recent]) | unique | length),
 matched_first_role: ($opening | paired("role_pair")),
 matched_third_period: ($third | paired("pair")),
 train_nearest_first_role: ($opening | nearest),
 train_nearest_third_period: ($third | nearest)} as $separation |
require($checked.cases == ($case | length) and $checked.turns == ($opening | length) and
        $checked.rows == $packet[0].rows and $checked.cases == $packet[0].cases and
        $checked.instruction_separation == $separation;
        "TRAIN reconstructed dimensions, pair distances or nearest-neighbor counts disagree with prefit") |
{fit_request_sha256:$checked.fit_request_sha256, teacher_sha256:$checked.teacher_sha256,
 cases:$checked.cases, rows:$checked.rows, turns:$checked.turns, separation:$separation, map:$map}
