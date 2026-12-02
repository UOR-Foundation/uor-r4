def n(f): map(select(f))|length;
def hist: group_by(.)|map({value:.[0],n:length});
def results($a;$p):
 {arm:$a,pass:$p,rows:length,exact:n(.[$a][$p].exact),
  stops:n(.intent=="stop" and .[$a][$p].exact),continues:n(.intent=="continue" and .[$a][$p].exact),
  exact_pairs:(group_by(.pair)|n(length==2 and all(.[];.[$a][$p].exact))),
  home_copy:n(.[$a][$p].home_copy),home_release:n(.[$a][$p].release_verified),
  retry:n(.[$a].retry),terminals:([.[]|.[$a][$p].terminal]|hist),
  winners:([.[]|.[$a][$p].target|if .==null then null else {winner,source_role,token:.realized.emitted} end]|hist),
  wrong:([.[]|.[$a][$p].first_wrong|select(.!=null)|{index,expected,actual}]|hist),
  delta:([.[]|(.[$a][$p].first_wrong.index) as $x | .native[$p].first_wrong.index as $y |
          if $x==null and $y==null then "both_exact" elif $x==null then "resolved" elif $y==null then "regressed" else $x-$y end]|hist)};
def all_arms: [("native","block","assistant") as $a|("first","returned") as $p|results($a;$p)];
{all:all_arms,endings:(group_by(.ending)|map({ending:.[0].ending,results:all_arms})),
 frames:(group_by([.wording,.ending])|map({wording:.[0].wording,ending:.[0].ending,results:all_arms}))}
