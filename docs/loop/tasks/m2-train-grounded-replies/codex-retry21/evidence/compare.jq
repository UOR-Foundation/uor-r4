def hist: group_by(.)|map({key:(.[0]|tostring),value:length})|from_entries;
def shift($b;$s):
 if $b==null and $s==null then "both_exact" elif $s==null then "recovered_exact"
 elif $b==null then "lost_exact" elif $s>$b then "later" elif $s<$b then "earlier" else "same_offset" end;
def groupsummary:
 . as $rows | map(select(.reached)) as $r |
 {attempted:length,reached:($r|length),arms:(reduce ["baseline","correct","swapped"][] as $a ({};
   .[$a]={replies_changed:([$r[]|select(.blanket[$a].reply!=.selective[$a].reply)]|length),
     first_wrong_move:([$r[]|shift(.blanket[$a].first;.selective[$a].first)]|hist)} +
     (reduce ["blanket","selective"][] as $p ({};
       .[$p]={exact:([$r[]|select(.[$p][$a].exact)]|length),
       through_period:([$r[]|select(.[$p][$a].through_period)]|length),
       correct_next:([$r[]|select(.[$p][$a].boundary_correct)]|length),
       offsets:([$r[]|.[$p][$a].first//"exact"]|hist),
       first_tokens:([$r[]|.[$p][$a]|select(.exact==false)|[.expected,.actual]|tojson]|hist)}))))};
($sel[0].rows|INDEX(.id)) as $s |
[.rows[] as $b | $s[$b.id] as $t |
 if $t==null or $b.gold!=$t.gold or $b.pair_id!=$t.pair_id or $b.intent!=$t.intent or $b.reached!=$t.reached then error("cohort mismatch") else
 ($b|{id,pair_id,intent,wording,reached}) + {blanket:($b|{baseline,correct,swapped}),selective:($t|{baseline,correct,swapped})} end] as $rows |
{all:($rows|groupsummary),intent:($rows|group_by(.intent)|map({key:.[0].intent,value:groupsummary})|from_entries),
 wording:($rows|group_by([.wording,.intent])|map({wording:.[0].wording,intent:.[0].intent,result:groupsummary})),
 pairs_exact:($rows|group_by(.pair_id)|. as $pairs | reduce ["blanket","selective"][] as $p ({};.[$p]=([$pairs[]|select(length==2 and all(.[];.reached and .[$p].correct.exact))]|length)))}
