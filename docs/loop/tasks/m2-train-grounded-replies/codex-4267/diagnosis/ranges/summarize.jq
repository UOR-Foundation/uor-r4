# Per-row order from reduce.cu is target class 0 then target class 1 per pair.
def counts: group_by(.)|map({key:.[0],value:length})|from_entries;
def relation($value; $target):
  if ($value|max)==4294967295 then "missing"
  elif $value[0]==$value[1] then "tie"
  elif $value[$target]<$value[1-$target] then "correct" else "opposite" end;
def pattern($left; $right):
  if $left=="missing" or $right=="missing" then "missing"
  elif $left=="tie" and $right=="tie" then "both-ties"
  elif $left=="tie" or $right=="tie" then "one-tie"
  elif $left==$right then "both-"+$left else "common-winner" end;
def classify($a; $b; $field):
  (if $field=="all" and $a.axis=="release" and $a.witness==0 then ["missing","missing"]
   else [relation($a[$field];0),relation($b[$field];1)] end) as [$left,$right] |
  {rows:[$left,$right],pattern:pattern($left;$right)};
def pair:
  sort_by(.side) as [$a,$b] |
  if length!=2 or $a.side!=0 or $b.side!=1 or
    [$a.id,$a.family,$a.axis,$a.witness,$a.width]!=[$b.id,$b.family,$b.axis,$b.witness,$b.width]
  then error("reduction outputs do not match one pair")
  else
    {id:$a.id,family:$a.family,axis:$a.axis,witness:($a.witness==1),
     width:$a.width,sides:[$a,$b],
     coverage:(if $a.witness==0 then "missing-witness"
               elif ($a.edit_stop-$a.edit_start)==0 or ($b.edit_stop-$b.edit_start)==0 then "missing-edit"
               elif ($a.invariant_stop-$a.invariant_start)==0 or ($b.invariant_stop-$b.invariant_start)==0
               then "missing-invariant" else "both-restrictions" end),
     asymmetric:(($a.edit_stop-$a.edit_start)!=($b.edit_stop-$b.edit_start)),
     all:classify($a;$b;"all"),edit:classify($a;$b;"edit"),invariant:classify($a;$b;"invariant")}
   end;
def summary:
  . as $pairs |
  {pairs:length,coverage:(map(.coverage)|counts),asymmetric:([.[]|select(.asymmetric)]|length)} +
  (reduce ["all","edit","invariant"][] as $arm ({};
    .[$arm]={patterns:([$pairs[]|.[$arm].pattern]|counts),rows:([$pairs[]|.[$arm].rows[]]|counts)})) +
  {edited_transition:(map(.all.pattern+" -> "+.edit.pattern)|counts),
   edit_only_new_strict: ([.[]|select(.coverage=="both-restrictions" and .all.pattern!="both-correct"
                                      and .edit.pattern=="both-correct" and .invariant.pattern!="both-correct")]|length),
   also_invariant_new_strict: ([.[]|select(.coverage=="both-restrictions" and .all.pattern!="both-correct"
                                         and .edit.pattern=="both-correct" and .invariant.pattern=="both-correct")]|length)};
[inputs|split("\t")|
 if length!=19 then error("unexpected reduction output width") else . end |
 . as [$id,$family,$axis] | (.[3:]|map(tonumber)) as
   [$side,$witness,$row,$width,$all_start,$all_stop,$edit_start,$edit_stop,$invariant_start,$invariant_stop,
    $a0,$a1,$e0,$e1,$i0,$i1] |
 {id:$id,family:$family,axis:$axis,side:$side,witness:$witness,row:$row,width:$width,
  all_start:$all_start,all_stop:$all_stop,edit_start:$edit_start,edit_stop:$edit_stop,
  invariant_start:$invariant_start,invariant_stop:$invariant_stop,
  all:[$a0,$a1],edit:[$e0,$e1],invariant:[$i0,$i1]}] |
group_by([.axis,.id])|map(pair) |
if length!=512 then error("missing total denominator") else . end |
group_by(.axis) |
map(
  if length!=256 then error("missing axis denominator") else . end |
  {key:.[0].axis,value:{
    issued:summary,
    witness_matched:(map(select(.witness))|summary),
    fully_matched:(map(select(.coverage=="both-restrictions"))|summary),
    fully_matched_equal_counts:(map(select(.coverage=="both-restrictions" and (.asymmetric|not)))|summary),
    families:(group_by(.family)|map({key:.[0].family,value:{issued:summary,
          fully_matched:(map(select(.coverage=="both-restrictions"))|summary)}})|from_entries),
    pair_rows:.}}) |from_entries
