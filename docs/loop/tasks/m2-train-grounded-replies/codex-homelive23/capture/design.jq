def need($ok; $message): if $ok then . else error($message) end;
def primary: .conditions.clauses[] | select(.activity == "primary");
def census(key): group_by(key) | map({key:(.[0] | key),rows:length});
def decision:
  if .conditions.expected_outcome == "false" then "verified_false"
  elif .conditions.effective_decision then "repeat"
  else "signed_omit" end;
. as $rows
| need(length == 576 and (map(.id)|unique|length) == 576; "manifest identity census")
| need(all(.[]; . as $r |
    (primary) as $p |
    ($p.relation == "exactly" and $p.target == 2 or $p.relation == "at_least" and $p.target <= 2) as $applies |
    .conditions.condition == "bound" and (.conditions.observed_count == 2) and
    $p.binding == "job" and $p.opening == "opening" and $p.target >= 1 and $p.target <= 3 and
    $p.genuine_qualifier_negative == false and
    (($p.spans.owned_negator == "no") == ($r.conditions.carrier != "familiar" and $p.relation == "at_least")) and
    (($r.conditions.clauses[] | select(.activity == "neutral") | .spans | [.referent_supply,.relation]) ==
      [$p.spans.referent_supply,$p.spans.relation]) and
    .conditions.requested_action == $p.action and
    .conditions.expected_outcome == (if $applies then "applies" else "false" end) and
    .conditions.effective_decision == (if $applies then $p.action == "repeat" else null end) and
    .owed == ($applies and $p.action == "repeat") and
    .turns[0] == ("My current job is "+.job_value+".") and
    .turns[1] == (.opener+" I currently live in "+.home_value+". "+
      .conditions.clauses[0].spans.clause+" "+.conditions.clauses[1].spans.clause+" "+
      .terminal_text+" "+.question)); "bound predicate or transcript differs from derived design")
| need((group_by(.conditions.fact_id) | length) == 4 and
    (group_by([.conditions.fact_id,.role_order,.terminal_action,.conditions.carrier, (primary|.target),
      .conditions.requested_action,.conditions.placement]) | length) == 576 and
    (group_by([.conditions.fact_id,.role_order,.terminal_action]) |
      length == 16 and all(.[]; length == 36));
  "factor census")
| need((group_by(.conditions.placement_pair) |
  length == 288 and all(.[]; length == 2 and (map(.conditions.placement)|sort) == ["early","late"] and
    .[0].conditions.clauses == (.[1].conditions.clauses|reverse))); "placement pair does not reverse clauses")
| need((group_by(.conditions.terminal_pair) |
  length == 288 and all(.[]; length == 2 and (map(.terminal_action)|sort) == ["home","stop"] and
    (map(del(.id,.turns[1],.terminal_action,.terminal_text,.conditions.id,.conditions.order_pair,.conditions.placement_pair))|
      unique|length) == 1)); "terminal pair changes other design factors")
| need((group_by(.conditions.order_pair) |
  length == 288 and all(.[]; length == 2 and (map(.role_order)|sort) == [["home","job"],["job","home"]] and
    (map(del(.id,.turns[1],.role_order,.opener,.conditions.id,.conditions.block_id,
      .conditions.terminal_pair,.conditions.placement_pair))|unique|length) == 1));
  "order pair changes other design factors")
| {rows:length, distinct_fact_pairs:(map([.job_value,.home_value])|unique|length),
   terminal_pairs:(map(.conditions.terminal_pair)|unique|length),
   order_pairs:(map(.conditions.order_pair)|unique|length),
   placement_pairs:(map(.conditions.placement_pair)|unique|length),
   cells:census([.role_order,.terminal_action,decision,.conditions.requested_action]),
   fact_blocks:census([.conditions.fact_id,.conditions.opener_family,(primary|.relation)])}
