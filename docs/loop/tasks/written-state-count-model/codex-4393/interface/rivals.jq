# Turn each stock candidate into a target/non-target tally, then discard its raw key.
# This asks about distinguishing all addresses the ordinary ranker actually sees.
def target_class($g; $s):
  ([$g.mentions[] | select(.tokens==$s) | .role]|first) as $role |
  if $role=="requested" then 0 elif $role=="excluded" then 1 else 2 end;
def initial: {rows:0, ambiguous:0, next:0, population:[0,0,0],
               identity:{}, positional:{}, in_row_tie:{identity:[0,0],positional:[0,0]}};
def stats:
  [.[]] as $classes
  | {keys:length,
     mixed_keys:([$classes[]|select(map(select(.>0))|length>1)]|length),
     occurrences_in_mixed_keys:([$classes[]|select(map(select(.>0))|length>1)|add]|add // 0),
     minimum_three_way_errors:([$classes[]|add-max]|add // 0),
     keys_with_requested_and_non_target:([$classes[]|select(.[0]>0 and .[2]>0)]|length),
     keys_with_excluded_and_non_target:([$classes[]|select(.[1]>0 and .[2]>0)]|length)};
reduce inputs as $f (initial;
  .next as $i | $grade[0][$i] as $g
  | if $f.index!=$i or $f.prefix!=$g.prefix then error("row or prefix mismatch") else . end
  | .next+=1
  | if $g.category=="ambiguous" then .ambiguous+=1 else
      .rows+=1 |
      [$f.candidates[]|.span as $s|{span:$s,label:target_class($g;$s),identity:(.identity|join(",")),positional:(.positional|join(","))}] as $sites |
      reduce $sites[] as $s (.;
        .population[$s.label]+=1 |
        reduce ("identity","positional") as $mode (.;
          $s[$mode] as $key |
          .[$mode][$key] = ((.[$mode][$key] // [0,0,0]) | .[$s.label]+=1) |
          if $s.label<2 and any($sites[]; .span!=$s.span and .[$mode]==$key)
          then .in_row_tie[$mode][$s.label]+=1 else . end))
    end)
| if .next!=3648 or .ambiguous!=64 or .population[:2]!=[1536,4608]
  then error("incomplete candidate census") else . end
| {rows,ambiguous_rows_excluded:.ambiguous,
   population_order:["requested","excluded","non_target"],
   population, identity:(.identity|stats), positional:(.positional|stats),
   gold_targets_with_identical_competing_span_within_row:.in_row_tie}
