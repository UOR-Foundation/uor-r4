# Compute exact cardinality under disjoint matching keys. No event may supply two controls.
def need($ok;$reason): if $ok then . else error($reason) end;
def fork($a;$b):
  first(range(0;([($a.target|length),($b.target|length)]|min)) | select($a.target[.]!=$b.target[.]));
def labels($rows):
  [$rows|group_by(.group_id)[]|sort_by(.version,.slot) as $g|
   $g[0].edited_slot as $e|
   need(($e==0 or $e==1) and all($g[];.edited_slot==$e) and
        [$g[]|[.version,.slot]]==[[0,0],[0,1],[1,0],[1,1]] and
        $g[1-$e].target==$g[3-$e].target and $g[$e].target!=$g[2+$e].target and
        $g[0].target!=$g[1].target and $g[2].target!=$g[3].target;"invalid question/edit design") |
   [fork($g[0];$g[1]),fork($g[2];$g[3])] as $q | fork($g[$e];$g[2+$e]) as $f |
   $g[] as $row | range(0;($row.target|length)-1) as $i |
   {article:$row.group_id,row:$row.id,offset:$i,id:$row.target[$i],
    question:($i==$q[$row.version]),fact:($row.slot==$e and $i==$f)} |
   .+{marked:(.question or .fact)}];
def signature($dims): . as $e | [$dims[] as $name | $e[$name]];
def cap($events;$dims):
  [$events|group_by(signature($dims))[]|
    (map(select(.marked))|length) as $n | (length-$n) as $m |
    {marked:$n,unmarked:$m,matches:([$n,$m]|min)}] |
  {dimensions:$dims,maximum_disjoint_matches:(map(.matches)|add),
   unmatched_marks:(map(.marked-.matches)|add),groups_with_shortage:(map(select(.marked>.unmarked))|length)};
.rows as $rows |
need(.cohort=="train" and ($rows|length)==96 and ($rows|group_by(.group_id)|length)==24 and
     all(range(96);. as $i|$rows[$i].id==$i) and all($rows[];.target[-1]==1 and (.target[:-1]|all(.[];.>1 and .<4096)));"invalid TRAIN input") |
labels($rows) as $all |
{cohort:"TRAIN",comparison:"distinct lexical positions available for a disjoint sham in one pass",
 marked:([$all[]|select(.marked)]|length),unmarked:([$all[]|select(.marked|not)]|length),
 marked_opening:([$all[]|select(.marked and .offset==0)]|length),
 unmarked_opening:([$all[]|select((.marked|not) and .offset==0)]|length),
 question_only:([$all[]|select(.question and (.fact|not))]|length),
 fact_only:([$all[]|select(.fact and (.question|not))]|length),
 both:([$all[]|select(.fact and .question)]|length),
 maximums:([["article","id","offset"],["article","id"],["article","offset"],["id","offset"],["id"],["offset"],["article"],[]]|
 map(. as $dims |cap($all;$dims)))}
