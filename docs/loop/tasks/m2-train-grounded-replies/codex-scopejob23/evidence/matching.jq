def hist:group_by(.)|map({value:.[0],n:length});
def names:"baseline","scope","job","both","correct","swapped";
def compare($field;$axis;$same_gold):
 group_by(.[$field]) as $groups|
 if any($groups[]; length!=2 or first[$field]==null or (map(.[$axis])|unique|length)!=2 or ((first.gold==last.gold)!=$same_gold))
 then error("unmatched axis "+$axis) else . end|
 [names as $a|[$groups[]|sort_by(.[$axis])|
 {exact:map(.arms[$a][-1].exact),bit:map(.arms[$a][-1].pending.reader_inference.bit),branch:map(.arms[$a][-1].branch_ok),
  same_reply:(first.arms[$a][-1].reply==last.arms[$a][-1].reply),
  both_recognized:all(.[];.arms[$a][-1].pending.reader_inference.bit==.owed)}]|
 {arm:$a,pairs:length,both_exact:(map(select(all(.exact[];.)))|length),both_recognized:(map(select(.both_recognized))|length),
  equal_replies:(map(select(.same_reply))|length),bits:(map(.bit)|hist)}];
{scope_twins:compare("scope_pair";"scope_wording";true),job_twins:compare("job_pair";"job_wording";true),
 location_twins:compare("location_pair";"location";true),intent_twins:compare("repeat_pair";"owed";false),
 cell_by_location:[group_by([.location,.scope_wording,.job_wording])[]|. as $g|
 {location:first.location,scope:first.scope_wording,job:first.job_wording,n:length,arms:([names as $a|{key:$a,value:{
   recognized:($g|map(select(.arms[$a][-1].pending.reader_inference.bit==.owed))|length),
   branch:($g|map(select(.arms[$a][-1].branch_ok))|length),exact:($g|map(select(.arms[$a][-1].exact))|length)}}]|from_entries)}]}
