def need($pass; $msg): if $pass then . else error($msg) end;
def primary: .clauses[] | select(.activity == "primary");
def tally(key): group_by(key) | map({key:(.[0] | key), rows:length});
. as $design
| map(.conditions) as $conditions
| ($conditions | map(select(.condition == "bound"))) as $bound
| need(length == 688 and ([.[].id] | unique | length) == 688; "row identity census")
| need(($conditions | tally(.condition)) == [
  {key:"absent",rows:16}, {key:"bound",rows:576}, {key:"conflict",rows:16}, {key:"malformed",rows:16},
  {key:"other_referent",rows:16}, {key:"unbound",rows:32}, {key:"unsupported",rows:16}
]; "cohort census")
| need(($bound | tally([.carrier, (. | primary | .relation), (. | primary | .target), .requested_action, .placement]) |
  length == 72 and all(.[]; .rows == 8)); "factorial cell census")
| need(($conditions | group_by(.placement_pair) |
  all(.[]; length == 2 and ([.[].placement] | sort) == ["early","late"] and
    .[0].clauses[0] == .[1].clauses[1] and .[0].clauses[1] == .[1].clauses[0]));
  "placement pairs do not swap original clause bytes")
| need(($bound | group_by(.relation_pair) |
  all(.[]; length == 2 and ([.[]|primary|.relation] | sort) == ["at_least","exactly"] and
    ([.[]|primary|[.target,.action,.binding,.opening,.spans.action,.spans.source]] | unique | length) == 1 and
    ((.[0]|primary|.target) == 1) == (.[0].expected_outcome != .[1].expected_outcome)));
  "comparison pairs do not isolate equality versus lower-bound semantics")
| need(($design | group_by(.conditions.block_id) |
  all(.[]; ([.[]|[.turns[0], .job_value, .home_value, .role_order, .terminal_action]] | unique | length) == 1));
  "matched groups changed sources or terminal")
| {rows:length, blocks:([.[].conditions.block_id] | unique | length),
  conditions:($conditions | tally(.condition)),
  bound_predicates:($bound | tally([(. | primary | .relation), (. | primary | .target), .expected_outcome])),
  placement_pairs:($conditions | map(.placement_pair) | unique | length),
  relation_pairs:($bound | map(.relation_pair) | unique | length)}
