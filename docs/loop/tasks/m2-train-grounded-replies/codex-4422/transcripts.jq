def by_case($rows): $rows|INDEX(.case_id);
def reply($case):
    $case.ordinary | {text, stop, generated_ids, span:.p4_extract_interval.span};
by_case($old) as $baseline | by_case($fit) as $trained | by_case($control) as $swapped |
by_case($fresh_gold+$retention_gold) as $answers |
[$messages[] | .case_id as $id |
 {case_id:$id,section:(if ($retention_gold|any(.case_id==$id)) then "retention" else "fresh" end),
  message:.text, expected:$answers[$id].expected,incumbent:reply($baseline[$id]),
  aligned:reply($trained[$id]),exchanged:reply($swapped[$id])}] |
if length!=14 or (any(.[]; .incumbent.stop==null or .aligned.stop==null or .exchanged.stop==null)) then error("missing captured reply") else . end
