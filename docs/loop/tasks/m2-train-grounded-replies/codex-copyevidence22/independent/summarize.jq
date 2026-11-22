def counts:
  {rows, retried, first_exact, returned_exact, first_terminals, returned_terminals,
   first_errors:([.first_wrong[] | {index:.label.index, action:.label.action, rows}]|
     group_by([.index,.action])|map({index:.[0].index,action:.[0].action,rows:(map(.rows)|add)})),
   returned_errors:([.returned_wrong[] | {index:.label.index, action:.label.action, rows}]|
     group_by([.index,.action])|map({index:.[0].index,action:.[0].action,rows:(map(.rows)|add)}))};
def overall: {overall:(.overall|counts),pairs,
  by_ending:[.by_ending[] | {ending, overall:(.overall|counts),
    by_intent:[.by_intent[] | {intent} + counts]}]};
["prior","baseline","entry","advance","both","wrong","stale"] as $modes |
if length != ($modes|length) then error("arm summary coverage")
else to_entries | map(.key as $i|.value |
  {arm:$modes[$i], matched:(.matched|overall), crossed:(.crossed|overall),
   fixed_states:[.fixed_states[]|{state, by_ending:[.by_ending[]|{ending, overall:(.overall|counts)}]}]})
end
