def goldspan: if .start == null then null else {start,end} end;
($truth|INDEX(.case_id)) as $index |
map(. as $row | ($index[.case_id]) as $t |
    {case_id, pair:$t.group, supported:($t.start!=null), correct:($row.scores.selection.span==($t|goldspan)), has_source:($row.scores.selection.span!=null)}) as $rows |
if ($rows|length)!=288 or ($rows|map(.case_id)|unique|length)!=288 or ($rows|group_by(.pair)|any(length!=2)) then error("incomplete physical roster") else
{rows:($rows|length),source_correct:([$rows[]|select(.supported and .correct)]|length),source_total:([$rows[]|select(.supported)]|length),noread_correct:([$rows[]|select((.supported|not) and .correct)]|length),noread_total:([$rows[]|select(.supported|not)]|length),pairs_correct:($rows|group_by(.pair)|map(select(all(.[];.correct)))|length),pairs:($rows|group_by(.pair)|length)} end
