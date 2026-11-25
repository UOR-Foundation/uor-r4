def first_comparison($new; $old):
  {exact_before:$old.exact_through_eos, exact_after:$new.exact_through_eos,
   source_exact_before:$old.original_source_exact_through_eos,source_exact_after:$new.original_source_exact_through_eos,
   first_wrong_before:$old.first_wrong,first_wrong_after:$new.first_wrong,
   first_wrong_origin_before:$old.first_wrong_origin,first_wrong_origin_after:$new.first_wrong_origin,
   index_shift:(if $old.first_wrong.index!=null and $new.first_wrong.index!=null then
      $new.first_wrong.index - $old.first_wrong.index else null end)};
(.rows[0].results|keys|map(select(.=="capped" or .=="uncapped"))) as $arms |
[.rows[] | . as $row | . + {shifts:($arms|map(. as $arm | {key:$arm,value:
   (["signed","joint"]|map(. as $base | {key:$base,value:{
      first:first_comparison($row.results[$arm].first;$row.results[$base].first),
      returned:first_comparison($row.results[$arm].returned;$row.results[$base].returned)}})|from_entries)})|from_entries)}] as $rows |
([$rows[] | . as $r | [$arms[] | $r.shifts[.].joint.returned] as $shift |
   select(any($shift[]; .exact_before!=.exact_after or .first_wrong_before!=.first_wrong_after))] |
   group_by([.placement,.wrapper,.expected_admission]) | map(.[0].id)) as $examples |
$rows[] | .id as $id | . + {example:(if .cohort=="regress" then true else ($examples|index($id))!=null end)}
