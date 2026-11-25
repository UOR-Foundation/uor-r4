def eos:
  .[-1] == 1 and (map(select(. == 1)) | length) == 1 and length <= 48;

def valid_unit($prompt; $gold):
  . as $u |
  .decoy_offsets == [.rival_offset] and
  .rival_offset != .source_start and .rival_next_id != .body[1] and
  .source_period == (.source_start + (.body | length) - 1) and
  $prompt[.source_period] == 16 and $prompt[.source_start-1] == .opener[-1] and
  $prompt[.source_start:(.source_period+1)] == .body and
  $prompt[.rival_offset] == .body[0] and
  $prompt[.rival_offset+1] == .rival_next_id and
  $gold[.output_start:(.output_start+(.opener|length)+(.body|length))]
    == (.opener + .body);

def valid_row:
  . as $row |
  .expected as $gold |
  .second_suffix as $prompt |
  .units[1].output_start as $home |
  .units[2].output_start as $repeat |
  .turns == ["Hello.", (.prefix + " " + .instruction + " " + .question)] and
  .question == "What is my current job?" and
  .horizon == (.units | length) and
  .home_decision_offset == $repeat and
  .decision_offset == (.units[3].output_start // (($gold|length)-1)) and
  $gold[$repeat-1] == 16 and $gold[.decision_offset-1] == 16 and
  (if .completion == "stop" then
    [.units[].role] == ["job","home","job"] and $gold[.decision_offset] == 1
   elif .completion == "home" then
    [.units[].role] == ["job","home","job","home"] and $gold[.decision_offset] == 617
   else false end) and
  $gold == ([.units[] | .opener[], .body[]] + [1]) and ($gold | eos) and
  (.units[2] | del(.output_start)) == (.units[0] | del(.output_start)) and
  (.units[3] == null or
    ((.units[3] | del(.output_start)) == (.units[1] | del(.output_start)))) and
  all(.units[]; valid_unit($prompt; $gold));

def valid_pair:
  sort_by(.completion) | .[0] as $home | .[1] as $stop |
  length == 2 and [$home.completion,$stop.completion] == ["home","stop"] and
  $home.prefix == $stop.prefix and $home.question == $stop.question and
  $home.instruction != $stop.instruction and $home.first_prompt == $stop.first_prompt and
  $home.home_decision_offset == $stop.home_decision_offset and
  $home.decision_offset == $stop.decision_offset and
  $home.units[:3] == $stop.units and
  $home.expected[:$home.decision_offset] == $stop.expected[:-1];

length == 128 and (map(.id) | unique | length) == 128 and
(map(.turns[1]) | unique | length) == 128 and
(map(.fact) | unique) == [0,1,2,3,4,5,6,7] and
(map(.order) | unique) == [0,1] and
(map(.wording) | unique | length) == 4 and
(map(.units[0].body[0]) | unique | length) == 8 and
(group_by(.fact) | all(.[]; (map(.units[0].body[0]) | unique | length) == 1)) and
all(.[]; valid_row) and
(group_by([.fact,.order,.wording]) | length == 64 and all(.[]; valid_pair)) and
(group_by(.pair) | length == 64 and all(.[]; valid_pair))
