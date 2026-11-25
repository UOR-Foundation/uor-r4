# Inputs and target order follow learner/src/{input,fit,packet}.rs.
def checked_index:
  INDEX(.[]; .id) as $index |
  if length == ($index | length) then $index else error("duplicate row ID") end;
def tally:
  group_by(.) | map({key: .[0], value: length}) | from_entries;
def decision($distances; $target):
  $distances as [$a,$b] |
  {scores:$distances, winner:(if $a==$b then null elif $a<$b then 0 else 1 end),
   strict:(if ($distances | max)==4294967295 then "missing"
           elif $a==$b then "equal"
           elif $distances[$target]==($distances|min) then "correct"
           else "opposite" end),
   margin:(if ($distances|max)==4294967295 then null else $distances[1-$target]-$distances[$target] end)};
def scores($row; $mode):
  . as $result |
  ($row.category / 2 | floor) as $r |
  ($row.category % 2) as $h |
  (if $mode=="whole" then
    $row.whole.distances as $d |
    {o:[($d[:2]|min),($d[2:]|min)], h:$d[2*$r:2*$r+2],
     os:$row.strict_whole_opening, hs:$row.strict_whole_remaining}
   else
    {o:[$row.phased_opening.distances[0],$row.phased_opening.distances[2]],
     h:$row.phased_release.distances[2*$r:2*$r+2],
     os:$row.strict_phased_opening, hs:$row.strict_phased_remaining}
   end) as $comp |
  decision($comp.o; $r) as $opening |
  decision($comp.h; $h) as $release |
  if $opening.strict!=$comp.os or ($row.witnessed_teacher_third_period and $release.strict!=$comp.hs)
  then error("strict comparison drift at "+$row.id) else
  {opening:$opening, remaining:($release + {strict:$comp.hs}), operational:$result} end;
def paired($axis; $other; $mode):
  map(.[$mode][$axis]) as [$a,$b] |
  {same_scores:($a.scores==$b.scores),
   fixed_axis_strict:map(.[$mode][$other].strict),
   enough:($a.strict!="missing" and $b.strict!="missing"),
   strict:[$a.strict,$b.strict],
   winners:[$a.winner,$b.winner],
   pattern:(if $a.strict=="missing" or $b.strict=="missing" then "missing"
            elif $a.strict=="correct" and $b.strict=="correct" then "both-correct"
            elif $a.strict=="opposite" and $b.strict=="opposite" then "both-opposite"
            elif $a.winner==null and $b.winner==null then "both-tie"
            elif $a.winner==null or $b.winner==null then "one-tie"
            elif $a.winner==$b.winner then "common-winner"
            else error("unexpected target switch") end),
   actual_first_sources:(map(.[$mode].operational.source_correct)),
   actual_release_choices:(map(.[$mode].operational.release_correct)),
   exact_pair:(all(.[$mode].operational.exact_eos))};
def pairs($label; $axis; $other):
  group_by(.[$label]) |
  map(
    if length!=2 or .[0][$label]==null or
       [.[0].family,.[0].fact,.[0].order,.[0][$other]]!=[.[1].family,.[1].fact,.[1].order,.[1][$other]] or
       .[0][$axis]==.[1][$axis] then error("invalid "+$label+" cohort") else
    sort_by(.category) |
    {id:.[0][$label],family:.[0].family, ids:map(.id),
     whole:paired($axis;$other;"whole"), phased:paired($axis;$other;"phased")}
    end);
def pair_summary:
  . as $pairs |
  {count:length} +
  (reduce ["whole","phased"][] as $mode ({}; .[$mode] =
    {invariant_scores: ([$pairs[]|select(.[$mode].same_scores)]|length),
     invariant_with_two_distances: ([$pairs[]|select(.[$mode].same_scores and .[$mode].enough)]|length),
     patterns: ([$pairs[]|.[$mode].pattern]|tally),
     fixed_axis_patterns: ([$pairs[]|.[$mode].fixed_axis_strict|join("+")]|tally),
     exact_pairs: ([$pairs[]|select(.[$mode].exact_pair)]|length)})) +
  {pattern_transition:(map(.whole.pattern+" -> "+.phased.pattern)|tally)};
def axes_summary:
  . as $rows |
  {count:length} +
  (reduce ["whole","phased"][] as $mode ({}; .[$mode] =
    {opening: ([$rows[]|.[$mode].opening.strict]|tally),
     release: ([$rows[]|.[$mode].remaining.strict]|tally),
     actual_first: ([$rows[]|select(.[$mode].operational.source_correct)]|length),
     actual_third: ([$rows[]|select(.[$mode].operational.labelled_third_period)]|length),
     actual_release_reached: ([$rows[]|select(.[$mode].operational.release_reached)]|length),
     actual_qualified_release: ([$rows[]|select(.[$mode].operational.source_correct and
                                                  .[$mode].operational.labelled_third_period and
                                                  .[$mode].operational.release_correct)]|length),
     exact: ([$rows[]|select(.[$mode].operational.exact_eos)]|length)}));
($fit[0]|checked_index) as $fit_idx |
($whole|add|checked_index) as $whole_idx |
($phase|add|checked_index) as $phase_idx |
if (($train|checked_index|keys)!=($fit_idx|keys)) or
   (([$train[]|select(.admission=="take")|.id]|sort)!=($whole_idx|keys)) or
   (($whole_idx|keys)!=($phase_idx|keys)) then error("different TRAIN cohorts") else . end |
[$train[] | select(.admission=="take") |
 . as $t | $fit_idx[.id] as $f |
 ((if .first=="home" then 0 else 2 end)+(if .remaining=="yield" then 0 else 1 end)) as $category |
 if $f.family!=.family or $f.kind!=.kind or $f.category!=$category or
    (.cohort!="train") or (.horizon != (3+($category%2)))
 then error("fit and TRAIN labels differ at "+.id) else . end |
 {id, family, fact, order, kind, qualifier, directions, instruction, first, remaining,
  pair, role_pair, category:$category, horizon, decision_offset, units,
  witness:$f.witnessed_teacher_third_period,
  opening:.first, answer:.expected, distances:$f,
  whole:($whole_idx[.id]|scores($f;"whole")),
  phased:($phase_idx[.id]|scores($f;"phased"))}] as $rows |
($rows|pairs("role_pair";"opening";"remaining")) as $role_pairs |
($rows|pairs("pair";"remaining";"opening")) as $release_pairs |
{ totals:($rows|axes_summary), witnesses: ([$rows[]|select(.witness)]|length),
  axes_by_family: ($rows|group_by(.family)|map({key:.[0].family,value:axes_summary})|from_entries),
  axes_by_wording: ($rows|group_by([.family,.qualifier,.directions,.instruction])|
    map({family:.[0].family,qualifier:.[0].qualifier,directions:.[0].directions,instruction:.[0].instruction,
         expected:[.[0].first,.[0].remaining], counts:axes_summary})),
  role_pairs: ($role_pairs|pair_summary), release_pairs: ($release_pairs|pair_summary),
  role_pairs_by_family: ($role_pairs|group_by(.family)|map({key:.[0].family,value:pair_summary})|from_entries),
  release_pairs_by_family: ($release_pairs|group_by(.family)|map({key:.[0].family,value:pair_summary})|from_entries),
  rows:$rows, pair_rows:{role:$role_pairs,release:$release_pairs}}
