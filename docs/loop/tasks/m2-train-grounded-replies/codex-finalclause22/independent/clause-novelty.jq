def normalize: ascii_downcase|gsub("^ +| +$";"");
($old[0]|map((.stop.text,.continue.text)|normalize)|unique) as $before |
(map(.clause_text|normalize)|unique) as $now |
{historical_spans:($before|length),fresh_clauses:($now|length),
 overlap:(($before+$now|group_by(.)|map(select(length>1)|.[0])))} |
if .historical_spans==8 and .fresh_clauses==16 and (.overlap|length)==0 then . else error("clause overlap") end
