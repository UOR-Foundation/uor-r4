def last_eos: .[-1]==1 and (map(select(.==1))|length)==1 and length<=48;
def valid_row:
  . as $row |
  .horizon as $h |
  .expected as $g |
  .second_suffix as $p |
  .completion as $c |
  .turns == ["Hello.", (.prefix + " " + .instruction + " " + .question)] and
  .question == "What is my current job?" and
  .expected == ([.units[] | .opener[],.body[]] + [1]) and
  ([.units[].role] == (["job","home","job","home"][:($h + (if $c=="continue" then 1 else 0 end))])) and
  all(.units[];
    . as $u |
    .decoy_offsets == [.rival_offset] and .rival_offset != .source_start and
    .source_period == (.source_start + (.body|length) - 1) and
    $p[.source_period]==16 and $p[.source_start-1]==.opener[-1] and
    $p[.source_start:(.source_period+1)] == .body and
    $p[.rival_offset]==.body[0] and $p[.rival_offset+1]==.rival_next_id and
    .rival_next_id!=.body[1] and
    $g[.output_start:(.output_start+(.opener|length)+(.body|length))]==(.opener + .body)) and
  (.expected|last_eos);
def valid_pair:
  sort_by(.completion) | .[0] as $go | .[1] as $stop |
  length==2 and [$go.completion,$stop.completion]==["continue","stop"] and
  $go.prefix==$stop.prefix and $go.question==$stop.question and
  $go.instruction!=$stop.instruction and $go.first_prompt==$stop.first_prompt and
  $go.horizon==$stop.horizon and $go.decision_offset==$stop.decision_offset and
  $go.units[:-1]==$stop.units and $go.expected[:$go.decision_offset]==$stop.expected[:-1] and
  $stop.decision_offset==(($stop.expected|length)-1) and $go.expected[$go.decision_offset]!=1;

length==128 and (map(.id)|unique|length)==128 and (map(.turns[1])|unique|length)==128 and
(map(.fact)|unique)==[0,1,2,3,4,5,6,7] and (map(.order)|unique)==[0,1] and
(map(.horizon)|unique)==[2] and (map(.wording)|unique|length)==4 and
(group_by([.fact,.order,.wording]) | length==64 and all(.[];length==2)) and
all(.[];valid_row) and (group_by(.pair)|length==64 and all(.[];valid_pair))
