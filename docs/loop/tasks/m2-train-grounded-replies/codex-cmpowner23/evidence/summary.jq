def n(f):map(select(f))|length;
def hist:group_by(.)|map({v:.[0],n:length});
def stats:{n:length,scope:n(.command),selected:n(.selected),known:n(.applied!=null),
    applicable:n(.outcome=="applies" and .want!=null),signed:n(.outcome=="applies" and .want!=null and .read==.want),
    false:n(.outcome=="false"),verified_false:n(.outcome=="false" and .applied==false and .read==null),
    erroneous_activation:n(.outcome=="false" and .read!=null),non_null:n(.read!=null),
    retry:n(.retried),initial_exact:n(.initial_exact==true),exact:n(.exact==true),scored:n(.exact!=null),at_gate:n(.wrong!=null and .wrong[0]==.gate)};
def moved($a;$b): if $a.wrong==$b.wrong then "same" elif $b.exact then "gain" elif $a.exact then "loss"
    elif $b.wrong[0]>$a.wrong[0] then "later" elif $b.wrong[0]<$a.wrong[0] then "earlier" else "different" end;
def compare($x;$y): {arms:[$x,$y],rows:length,decisions:n(.[$x].read!=.[$y].read),first_emissions:n(.[$x].actual!=.[$y].actual),
    movement:(map(moved(.[$x];.[$y]))|hist),
    errors:(map(select(.[$x].wrong!=.[$y].wrong)|[.[$x].wrong,.[$y].wrong])|hist)};
["baseline","owner","supply","both","wrong","owner_wrong"] as $names|
map(INDEX(.id)) as $all|if ($all|map(keys)|unique|length)!=1 then error("missing arm cases") else . end |
[$all[0][]|.id as $id|reduce range(0;6) as $i ({};.[$names[$i]]=$all[$i][$id])] as $rows |
def arms:$names[] as $arm|{arm:$arm,metrics:map(.[$arm])|stats};
($rows|map(select(.baseline.cohort=="bound"))) as $b|
{all:($rows|[arms]),bound:($b|[arms]),
 carriers:($b|group_by([.baseline.carrier,.baseline.relation])|map({k:[.[0].baseline.carrier,.[0].baseline.relation],arms:[arms]})),
 controls:($rows|group_by(.baseline.cohort)|map({k:.[0].baseline.cohort,arms:[arms]})),
 contrasts:($b|[compare("baseline";"owner"),compare("baseline";"supply"),compare("baseline";"both"),
     compare("owner";"both"),compare("supply";"both"),compare("baseline";"wrong"),compare("owner";"owner_wrong")]),
 separating:($b|map(select(.baseline.target==1))|group_by(.baseline.pair)|map(
   sort_by(.baseline.relation)|reverse|if map(.baseline.relation)!=["exactly","at_least"] then error("unmatched wording pair") else . end
   | . as [$eq,$ge]| [$names[] as $a | {arm:$a,carrier:$eq.baseline.carrier,
     observed:[$eq[$a].applied,$ge[$a].applied], signed:($eq[$a].read==null and $ge[$a].want!=null and $ge[$a].read==$ge[$a].want)}])
     |add|group_by([.arm,.carrier])|map({arm:.[0].arm,carrier:.[0].carrier,pairs:length,
           addressed_flip:n(.observed==[false,true] and .signed),right_bits:n(.signed)})),
 false_fallback:($b|map(select(.both.applied==false and .both.outcome=="false"))|
  {rows:length,extra_opener:n(.both.actual==2997),exact:n(.both.exact),retried:n(.both.retried)}),
 examples:([$b[]|select(.baseline.wrong!=.both.wrong)|{id:.baseline.id,clause:.baseline.clause,
     carrier:.baseline.carrier, old:.baseline.wrong,new:.both.wrong,decision:[.baseline.read,.both.read]}]|
       group_by([.carrier,.old,.new])|map(first))}
