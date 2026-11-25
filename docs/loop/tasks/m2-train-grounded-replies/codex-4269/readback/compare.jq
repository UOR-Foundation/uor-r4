def count($rows; test): [$rows[]|select(test)]|length;
def assert($ok;$why): if $ok then . else error($why) end;
def ids: map(.id)|sort;
def pair_view($pair;$from;$to):
  $pair | {id,kind,rows:[.ids[] | . as $id |
    {before:($from[$id]|with_entries(select(.key|IN("id","reached","action","text","first_wrong","wrong_origin","role","release","strict","exact","exact_original_copy")))),
     after:($to[$id]|with_entries(select(.key|IN("prompt","expected_text","reached","action","text","first_wrong","wrong_origin","role","release","strict","exact","exact_original_copy"))))}]};
def paired($axis;$from;$to):
  $a[0][$axis] as $pa | $b[0][$axis] as $pb |
  assert(($pa|ids)==($pb|ids);"different pair enrollments") |
  INDEX($pa[];.id) as $baseline |
  [$pb[]|. as $now | $baseline[.id] as $old |
    assert($now.ids==$old.ids and $now.kind==$old.kind;"pair membership changed") |
    .delta={direction_gain:($now.direction and ($old.direction|not)),
            direction_loss:(($now.direction|not) and $old.direction),
            practical_gain:($now.practical and ($old.practical|not)),
            practical_loss:(($now.practical|not) and $old.practical),
            coverage_gain:($now.coverage and ($old.coverage|not)),
            coverage_loss:(($now.coverage|not) and $old.coverage),
            both_covered:($now.coverage and $old.coverage),
            both_original_release:($now.release and $old.release),
            both_reader_matched:($now.matched and $old.matched),
            both_exact_gain:($now.exact and ($old.exact|not)),
            both_exact_loss:(($now.exact|not) and $old.exact),
            both_original_gain:($now.original and ($old.original|not)),
            both_original_loss:(($now.original|not) and $old.original)}] |
  group_by(.kind) | map(. as $pairs | {kind:.[0].kind,issued:length,
    tallies: (if length==0 then {} else .[0].delta|keys|map(. as $key | {key:$key,value:count($pairs;.delta[$key])})|from_entries end),
    examples: (sort_by([(.delta.direction_gain|not),(.delta.practical_gain|not),.id])|.[0]|pair_view(.;$from;$to))});
($a[0].rows|ids) as $ids |
assert(($b[0].rows|ids)==$ids and ($ids|unique)==$ids;"different row enrollments") |
assert($a[0].summary.cohort==$b[0].summary.cohort;"different cohorts") |
INDEX($a[0].rows[];.id) as $from | INDEX($b[0].rows[];.id) as $to |
[$ids[] | . as $id | $from[$id] as $old | $to[$id] as $now |
  assert([$old.has_target,$old.expected_text,$old.prompt]==[$now.has_target,$now.expected_text,$now.prompt]; "row reference changed") |
  {positive:($now.expected_admission=="take"),targeted:$now.has_target,
   earlier:($now.has_target and ($now.first_wrong.offset//49)<($old.first_wrong.offset//49)),
   later:($now.has_target and ($now.first_wrong.offset//49)>($old.first_wrong.offset//49)),
   same_visible_error:($now.has_target and $now.first_wrong==$old.first_wrong),
   different_error_same_offset:($now.has_target and $now.first_wrong.offset==$old.first_wrong.offset and $now.first_wrong!=$old.first_wrong),
   exact_gain:($now.exact and ($old.exact|not)), exact_loss:(($now.exact|not) and $old.exact),
   original_gain:($now.exact_original_copy and ($old.exact_original_copy|not)),
   original_loss:(($now.exact_original_copy|not) and $old.exact_original_copy),
   wrong_origin_appeared:($now.wrong_origin!=null and $old.wrong_origin==null),
   wrong_origin_disappeared:($now.wrong_origin==null and $old.wrong_origin!=null),
   wrong_origin_changed:($now.wrong_origin!=null and $old.wrong_origin!=null and $now.wrong_origin!=$old.wrong_origin)}] as $rows |
{cohort:$a[0].summary.cohort,from:$a[0].summary.arm,to:$b[0].summary.arm,issued:($ids|length),
 positive_movement:([$rows[]|select(.positive)] as $positive|$rows[0]|keys|map(. as $key|{key:$key,value:count($positive;.[$key])})|from_entries),
 row_movement:($rows[0]|keys|map(. as $key|{key:$key,value:count($rows;.[$key])})|from_entries),
 admission:paired("admission";$from;$to),role:paired("role";$from;$to),horizon:paired("horizon";$from;$to)}
