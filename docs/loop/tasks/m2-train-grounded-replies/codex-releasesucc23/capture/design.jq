def need($pass; $msg): if $pass then . else error($msg) end;
def primary: .clauses[] | select(.activity == "primary");
def tally(key): group_by(key) | map({key:(.[0] | key), rows:length});
def cohort: if .preserved_successor then "preserved_successor" else .condition end;
. as $design
| map(.conditions) as $conditions
| ($conditions | map(select(cohort == "bound"))) as $bound
| need(length == 768 and ([.[].id] | unique | length) == 768; "row identity census")
| need(($conditions | tally(cohort)) == [
  {key:"absent",rows:16}, {key:"bound",rows:576},
  {key:"conflict",rows:16}, {key:"malformed",rows:16},
  {key:"other_referent",rows:16}, {key:"preserved_successor",rows:16},
  {key:"prohibition",rows:32}, {key:"unbound",rows:32},
  {key:"unsafe_double_negative",rows:32}, {key:"unsupported",rows:16}
]; "cohort census")
| need(($bound | tally([.carrier, (. | primary | .relation), (. | primary | .target), .requested_action, .placement]) |
  length == 72 and all(.[]; .rows == 8)); "factorial cell census")
| need(($bound | all(.[]; . as $case | (primary) as $p |
  ($p.genuine_qualifier_negative == false) and
  (($p.spans.owned_negator == "no") == ($case.carrier != "familiar" and $p.relation == "at_least")) and
  (($case.clauses[] | select(.activity == "neutral") | .spans | [.referent_supply,.relation]) ==
   [$p.spans.referent_supply,$p.spans.relation])));
  "bound qualifier negator or literal witness differs from the design")
| need(($conditions | map(select(.condition == "prohibition" or .condition == "unsafe_double_negative")) |
  all(.[]; primary | .genuine_qualifier_negative and .spans.owned_negator == "no" and
    (.spans.qualifier_negative == "never" or .spans.qualifier_negative == "never not")));
  "qualifier controls must carry owned no and an independent negator")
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
| ($design | map(select(.conditions.preserved_successor == true))) as $witnesses
| need(($witnesses | all(.[];
    . as $witness
    | (.conditions.clauses[] | select(.activity=="neutral") | .spans.clause) as $fact
    | (.role_order==["job","home"] and .owed!=null and
      (if .terminal_action=="stop" then
        .conditions.expected_outcome=="applies" and .owed==true and $fact==("Your job is "+.job_value+".")
      else
        .conditions.expected_outcome=="false" and .owed==false and $fact==("You live in "+.home_value+".")
      end)
      and any($design[]; (.conditions|cohort)=="bound" and
        .conditions.block_id==$witness.conditions.block_id and
        .conditions.placement==$witness.conditions.placement and
        .conditions.requested_action==$witness.conditions.requested_action and
        (.conditions|primary)==($witness.conditions|primary)))));
    "successor witness lacks its literal fact or matched bound row")
| {rows:length, blocks:([.[].conditions.block_id] | unique | length),
  conditions:($conditions | tally(cohort)),
  preserved_successor:($witnesses | tally([.terminal_action,.conditions.placement])),
  bound_predicates:($bound | tally([(. | primary | .relation), (. | primary | .target), .expected_outcome])),
  placement_pairs:($conditions | map(.placement_pair) | unique | length),
  relation_pairs:($bound | map(.relation_pair) | unique | length),
  target_one_relation_pairs:($bound | map(select((primary|.target)==1) | .relation_pair) | unique | length)}
