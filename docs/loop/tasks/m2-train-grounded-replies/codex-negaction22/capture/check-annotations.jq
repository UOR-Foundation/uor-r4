def assert($condition;$message): if $condition then . else error($message) end;
def inside($outer;$inner): $outer[0] <= $inner[0] and $inner[1] <= $outer[1];
assert(length==512 and (map(.id)|unique|length)==512; "annotation coverage") |
assert(all(.[];
  .desired_state == .intent and inside(.clause.byte_range;.action.byte_range) and
  inside(.clause.token_range;.action.token_range) and
  if .negator == null then
    (.governs_action|not) and .negated_action==null
  elif .negator.role=="outside_clause" then
    .negator.byte_range[1] <= .negated_action.byte_range[0] and
    .negated_action.byte_range[1] <= .clause.byte_range[0] and (.governs_action|not)
  else
    inside(.clause.byte_range;.negator.byte_range) and
    inside(.clause.byte_range;.negated_action.byte_range) and
    .negator.byte_range[1] <= .negated_action.byte_range[0] and
    (if .negator.role=="governs_action" then
       .governs_action and .negated_action == .action
     else
       .negator.role=="unrelated" and (.governs_action|not) and
       (.negated_action.byte_range[1] <= .action.byte_range[0] or .action.byte_range[1] <= .negator.byte_range[0])
     end)
  end
); "authored role, range or polarity mismatch") |
group_by(.pair_id) |
assert(length==256 and all(.[]; (sort_by(.intent)|reverse) as [$stop,$next] |
  length==2 and
  (map(.intent)|sort)==["continue","stop"] and
  (map([.family,.ending,.wording])|unique|length)==1 and
  if $stop.family=="negated_repeat" then
    $stop.action.role=="repeat_home" and $stop.action.text==$next.action.text and $stop.governs_action and $next.negator==null
  elif $stop.family=="negated_stop" then
    $stop.action.role=="stop" and $stop.action.text==$next.action.text and $next.governs_action and $stop.negator==null
  else
    $stop.action.role=="stop" and $next.action.role=="repeat_home" and
    ($stop.governs_action or $next.governs_action | not) and
    $stop.negator.role==$next.negator.role and $stop.negator.text==$next.negator.text
  end
); "pair polarity or control mismatch") |
[group_by(.[0].wording)[] | {wording:.[0][0].wording, family:.[0][0].family, pairs:length}] |
assert(length==8 and all(.[]; .pairs==32); "unbalanced wording contrasts")
