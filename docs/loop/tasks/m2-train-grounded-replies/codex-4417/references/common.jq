($terms|split("\n")|map(select(length>0)|split("\t")|{key:.[0],value:.[1]})|from_entries) as $common
| $rows[0] | if (map(.pair|tostring)|unique|sort)!=($common|keys|sort) then error("missing invariant answer") else . end
| map(if .supported then . else .reference=$common[.pair|tostring] end)
| if (length!=44 or any(.[]; (.reference|length)==0) or
      any(group_by(.case_id)[];length!=2 or (map(.reference)|unique|length)!=(if .[0].supported then 2 else 1 end)))
  then error("support switch or invariant missing") else . end
