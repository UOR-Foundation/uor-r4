def need($v; $what): if $v then . else error($what) end;
$references[0] as $rows |
(INDEX(.cases[];.id)) as $old |
(.conditional_perfect_admission.unknown_takes | sort) as $requested |
need(.checked_scripts==512 and .matched_groups==128 and
  (.cases|length)==512 and ($old|length)==512 and ($rows|length)==512;
  "prior or current ordinary panel size changed") |
need(all($rows[]; . as $new | $old[$new.id] as $prior |
  [$new.id, $new.family, $new.placement_name, $new.admission, $new.stock.stop] ==
    [$prior.id, $prior.family, $prior.neutral, $prior.expected, $prior.stock_stop]);
  "prior audit and frozen panel differ in case identity") |
([$rows[]|select(.prior_take_unobserved)|.id]|sort) as $retained |
need(($requested|length)==36 and ($requested|unique|length)==36 and $retained==$requested;
  "the full 36 unobserved TAKE cases were not retained") |
need(all($retained[]; $old[.] as $prior |
  $prior.expected=="take" and $prior.outcome=="take_unobserved" and $prior.take_witnesses==[]);
  "prior unobserved TAKE qualification changed") |
{compared:($rows|length), enrolled_unobserved_takes:$retained, count:($retained|length)}
