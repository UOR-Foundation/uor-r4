map(INDEX(.id)) as $by |
if ([$by[]|keys]|unique|length)!=1 or ($by|length)!=4 then error("arm census") else . end |
[$by[0]|keys[] as $id|.[$id]|del(.passes)+{arms:([range(0;4) as $i|
 {key:(["baseline","veto","source","wrong"][$i]),value:$by[$i][$id].passes}]|from_entries)}]|
if all(group_by(.pair)[];map(.order)|sort==["home_first","job_first"]) then . else error("order pairs") end
