def dimensions: "history","forms","ahead","keys";
def key($d): .lookup[$d]|tojson;
def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
($cal[0]|map(select(.reached_home))) as $old |
map(select(.reached_home)) as $fresh |
[dimensions as $d |
 ($old|group_by(key($d))|map({key:(.[0]|key($d)),value:(map(.intent)|unique)})|from_entries) as $book |
 [$fresh[] as $r | ($book[($r|key($d))]//[]) as $labels |
  {id:$r.id,intent:$r.intent,wording:$r.wording,label:(if ($labels|length)==1 then $labels[0] else null end),
    verdict:(if ($labels|length)==0 then "unseen" elif ($labels|length)>1 then "ambiguous"
             elif $labels[0]==$r.intent then "correct" else "wrong" end)}] as $rows |
 {dimension:$d,historical_rows:($old|length),historical_distinct:($book|length),reached:($rows|length),
 outcomes:($rows|freq(.verdict)),per_wording:($rows|freq([.wording,.verdict])),rows:$rows}]
