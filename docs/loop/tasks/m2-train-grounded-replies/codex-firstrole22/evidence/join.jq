map(INDEX(.id)) as $by|
if ([$by[]|keys]|unique|length)!=1 then error("census") else . end|
[$by[0]|keys[] as $id|.[$id]|del(.passes)+{arms:([range(0;7) as $i|
 {key:(["baseline","neutral","inferred","inverted","job","home","stored"][$i]),value:$by[$i][$id].passes}]|from_entries)}]|
if all(group_by(.pair)[];map(.order)|sort==["home_first","job_first"]) then . else error("order pairs") end
