def hist: group_by(.)|map({value:.[0],n:length});
def n(f): map(select(f))|length;
def measure($a;$p):
 {arm:$a,pass:(if $p==0 then "first" else "retained" end),rows:length,
  stop:n(.intent=="stop" and .[$a][$p].exact),continue:n(.intent=="continue" and .[$a][$p].exact),
  exact_pairs:(group_by(.pair)|n(length==2 and all(.[];.[$a][$p].exact))),eos:n(.[$a][$p].terminal=="eos"),
  retries:n((.[$a]|length)>1),sources:([.[]|.[$a][$p].value_source_role]|hist),
  correct_value:n(.[$a][$p]|.value_index!=null and .value.emitted==.expected_value),
  value_through_period:n(.[$a][$p].value_through_period),streaks:([.[]|.[$a][$p].physical_streak]|hist),
  first_wrong:([.[]|.[$a][$p].first_wrong|select(.)|[.relative,.expected,.actual]]|hist),
  first_wrong_index:([.[]|.[$a][$p].first_wrong|select(.)|.index]|hist),
  reached:n(.[$a][$p].event_index!=null),
  native_to_arm:([.[]|.native[$p].first_wrong.index as $b|.[$a][$p].first_wrong.index as $t|
   if $b==null then (if $t==null then "both_exact" else "regression" end)
   elif $t==null then "recovered" else $t-$b end]|hist)};
def census:[("native","assistant","user") as $a|(0,-1) as $p|measure($a;$p)];
{all:census,endings:(group_by(.ending)|map({ending:.[0].ending,results:census}))}
