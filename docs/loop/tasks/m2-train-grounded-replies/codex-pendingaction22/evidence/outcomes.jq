def arms:"baseline","none","job","correct","swapped","inferred";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def metrics($a;$i): map(. as $r|.arms[$a][$i]+{owed:$r.owed})|
 {n:length,exact:n(.exact),lineage:n(.exact_physical),two:n(.first_two),correct_next:n(.branch_ok),
  owed:n(.owed),owed_job_restored:n(.owed and .first_two and .third_job.physical),
  unwanted_job:n((.owed|not) and .first_two and .third_job.physical),
  eos:n(.terminal=="eos"),terminals:map(.terminal)|hist,first_error:map(.wrong)|hist};
def data:[arms as $a|{arm:$a,initial:metrics($a;0),returned:metrics($a;-1),
 retries:n((.arms[$a]|length)>1),gained:n((.arms.baseline[-1].exact|not) and .arms[$a][-1].exact),
 lost:n(.arms.baseline[-1].exact and (.arms[$a][-1].exact|not))}];
def pairs($key;$factor):
 group_by(.[$key]) as $ps| if any($ps[];length!=2 or .[0][$key]==null or .[0][$factor]==.[1][$factor]) then error("bad pairs "+$key) else . end|
 [arms as $a|{arm:$a,n:($ps|length),
   both:([$ps[]|select(all(.[];.arms[$a][-1].exact))]|length),
   distinct_exact:([$ps[]|select(all(.[];.arms[$a][-1].exact) and .[0].arms[$a][-1].reply!=.[1].arms[$a][-1].reply)]|length),
   both_two:([$ps[]|select(all(.[];.arms[$a][-1].first_two))]|length),
   both_branches:([$ps[]|select(all(.[];.arms[$a][-1].branch_ok))]|length)}];
{overall:data,order_pairs:pairs("order_pair";"order"),repeat_pairs:pairs("repeat_pair";"owed"),terminal_pairs:pairs("terminal_pair";"terminal_action"),
 by_cell:[group_by([.order,.owed,.terminal_action])[]|{order:first.order,owed:first.owed,terminal:first.terminal_action,metrics:data}],
 by_wording:[group_by([.wording,.repeat_wording,.owed])[]|{wording:first.wording,repeat_wording:first.repeat_wording,owed:first.owed,metrics:data}]}
