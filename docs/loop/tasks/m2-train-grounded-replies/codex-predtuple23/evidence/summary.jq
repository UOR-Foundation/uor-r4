def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
def armname($rel;$count):(if $rel=="exactly" then "eq" else "ge" end)+($count|tostring);
def flip:if .=="exactly" then "at_least" else "exactly" end;
def stats:{n:length,read_true:n(.read==true),read_false:n(.read==false),nulls:n(.read==null),
 proper_active:n(.decision=="applies" and .want!=null and .read==.want),
 wrong_on_active:n(.decision=="applies" and .read!=null and .read!=.want),
 false_consumed:n(.decision=="false" and .read!=null),
 extra_unmet:n(.decision=="false" and (.actual==2997)),
 next_right:n(.expected!=null and .expected==.actual),exact:n(.exact==true),
 scored:n(.exact!=null),retried:n(.retries!=0)};
def arms: . as $group|["baseline","native","correct","swapped"]|map(. as $name|
 {arm:$name,result:([$group[]|.[$name]|select(.!=null)]|stats)});
def operands:{n:length,subject:n(.native.tuple.subject==.native.true_subject),
 relation:n(.native.tuple.relation==.native.relation),target:n(.native.tuple.target==.native.target),
 full:n(.native.tuple.subject==.native.true_subject and .native.tuple.relation==.native.relation and .native.tuple.target==.native.target),
 truth:n(.native.tuple.native!=null and .native.tuple.native==(.native.decision=="applies")),
 interpreted_false:n(.native.decision=="false" and .native.tuple.native==false),
 unknown:n(.native.tuple.native==null),status:map(.native.tuple.status)|hist};
def moved($a;$b):
 if $a.wrong==$b.wrong then "unchanged" elif $b.exact then "exact gain" elif $a.exact then "exact loss"
 elif $b.wrong[0]>$a.wrong[0] then "later" elif $b.wrong[0]<$a.wrong[0] then "earlier" else "different" end;
def delta($a;$b):{movement:map(moved(.[$a];.[$b]))|hist,
 tokens:map(select(.[$a].wrong!=.[$b].wrong)|[.[$a].wrong,.[$b].wrong])|hist,
 decision:map([.[$a].read,.[$b].read])|hist};
def pair_results: group_by(.native.pair) | map(sort_by(.native.relation)|reverse) |
 map(if length!=2 or map(.native.relation)!=["exactly","at_least"] then error("invalid relation pair") else . end|
    {target:.[0].native.target,carrier:.[0].native.carrier,
     sign:.[0].native.requested,truth:map(.native.tuple.native),read:map(.native.read),
     oracle:map(.correct.read),both_exact:all(.[];.native.exact)})|hist;
map(INDEX(.id)) as $a|["baseline","native","eq1","eq2","eq3","ge1","ge2","ge3"] as $names|
[$a[1][]|. as $r|(.id) as $id|{native:.,baseline:$a[0][$id],correct:null,swapped:null}|
 if ($r.relation=="exactly" or $r.relation=="at_least") and ([1,2,3]|index($r.target))!=null then
 .correct=$a[$names|index(armname($r.relation;$r.target))][$id]|
 .swapped=$a[$names|index(armname(($r.relation|flip);$r.target))][$id] else . end] as $rows|
($rows|map(select(.native.cohort=="bound"))) as $bound |
{n:($rows|length),bound:($bound|arms),operands:($bound|operands),
 carriers:($bound|group_by(.native.carrier)|map({key:.[0].native.carrier,arms:arms,operands:operands})),
 grid:($bound|group_by([.native.relation,.native.target])|map({key:[.[0].native.relation,.[0].native.target],arms:arms,operands:operands})),
 controls:($rows|group_by(.native.cohort)|map({key:.[0].native.cohort,arms:arms,states:map([.native.tuple.status,.native.locator,.native.read,.native.tuple.native])|hist})),
 from_baseline:($bound|delta("baseline";"native")),to_correct:($bound|delta("native";"correct")),
 matched:($bound|pair_results),unmet_fallback:($bound|map(select(.native.decision=="false"))|
 {cases:length,extra_job_at_gate:n(.native.actual==2997),exact:n(.native.exact),nulls:n(.native.read==null)})}
