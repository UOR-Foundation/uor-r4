# jq -f summarize.jq grades.json
def arms: ["baseline","correct","swapped"];
def hist: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def shift($a;$b):
  if $a==null and $b==null then "both_exact"
  elif $a==null then "lost_exact" elif $b==null then "recovered_exact"
  elif $b>$a then "later" elif $b<$a then "earlier" else "same_offset" end;
def summarize:
  . as $attempts | map(select(.reached)) as $rows |
  {attempted:($attempts|length),reached:($rows|length),
   arms:(reduce arms[] as $a ({};
      .[$a]={through_period:([$rows[]|select(.[$a].through_period)]|length),
             correct_next:([$rows[]|select(.[$a].boundary_correct)]|length),
             through_text:([$rows[]|select(.[$a].through_text)]|length),
             exact:([$rows[]|select(.[$a].exact)]|length),
             ended_eos:([$rows[]|select(.[$a].ended_eos)]|length),
             after_correct_period:([$rows[]|select(.[$a].through_period)|.[$a].boundary_actual//"absent"]|hist),
             first_wrong:([$rows[]|.[$a].first//"exact"]|hist),
             move_from_baseline:([$rows[]|shift(.baseline.first;.[$a].first)]|hist),
             error_location:([$rows[]|.[$a].phase]|hist)}))};
.rows as $rows | {
  all:($rows|summarize),
  intent:($rows|group_by(.intent)|map({key:.[0].intent,value:summarize})|from_entries),
  wording:($rows|group_by([.wording,.intent])|map({wording:.[0].wording,intent:.[0].intent,counts:summarize})),
  paired:($rows|group_by(.pair_id)|map(select(all(.[];.reached)))| . as $pairs |
    {reached_pairs:length,arms:(reduce arms[] as $a ({};
      .[$a]={both_next:([$pairs[]|select(all(.[];.[$a].boundary_correct))]|length),
             both_exact:([$pairs[]|select(all(.[];.[$a].exact))]|length)}))})}
