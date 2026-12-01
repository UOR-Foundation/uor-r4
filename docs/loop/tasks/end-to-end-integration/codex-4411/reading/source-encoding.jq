# Compare existing TRAIN labels and annotated original token intervals. No model output is used.
def need($condition; $why): if $condition then . else error($why) end;
def counts: group_by(.) | map({key:.[0],value:length}) | from_entries;
def count_field($key): map(select(.[$key]))|length;
def summarize:
 {rows:length,relation:map(.relation)|counts,
  exact_direct:count_field("direct"),
  exact_from_adjacent_source:count_field("direct_or_previous"),
  direct_or_with_separate_leading_space:count_field("direct_or_space")};
need($truth[0].cohort=="train" and ($projection[0].rows|type)=="array";"bad TRAIN input") |
need(($truth[0].rows|length)==96 and ($projection[0].rows|length)==96 and
     $census[0].cohort=="train" and ($census[0].groups_audit|length)==24;"bad roster") |
[range(96) as $i |
 $truth[0].rows[$i] as $t | $projection[0].rows[$i] as $p |
 $census[0].groups_audit[($i/4|floor)] as $g |
 $g.original_token_distances_to_prediction_for_both_facts[$i%4][$t.slot] as $dist |
 [$dist[] | ($p.prefix|length)-1-.] as $pos |
 need($p.id==$i and $t.id==$i and $g.group_id==$t.group_id and
      $t.slot==($i%2) and $t.version==(($i%4)/2|floor) and
      $t.target[-1]==1 and ($t.target|length)>1 and
      ($pos|length)>0 and $pos==[range($pos[0];$pos[-1]+1)] and
      $pos[0]>0 and $pos[-1]<($p.prefix|length);"invalid fact interval") |
 $p.prefix[$pos[0]:$pos[-1]+1] as $site | $t.target[:-1] as $target |
 ($target==$site) as $direct |
 ($target==([$p.prefix[$pos[0]-1]]+$site)) as $previous |
 ($target==([223]+$site)) as $space |
 {group:$t.group_id, edited_fact:($t.slot==$t.edited_slot),direct:$direct,
  direct_or_previous:($direct or $previous),direct_or_space:($direct or $space),
  relation: (if $direct then "direct" elif $space and $previous then "preceding_source_space"
             elif $space then "separate_space" elif $previous then "other_preceding_source_id"
             else "other_encoding" end)}] as $rows |
{cohort:"TRAIN",scope:"annotated source token span vs lexical reply original IDs before EOS",
 all:($rows|summarize), edited_year:($rows|map(select(.edited_fact))|summarize),
 unaffected_other:($rows|map(select(.edited_fact|not))|summarize),
 groups_all_four_direct:($rows|group_by(.group)|map(select(all(.[];.direct)))|length),
 groups_all_four_with_adjacent_source:($rows|group_by(.group)|map(select(all(.[];.direct_or_previous)))|length)}
