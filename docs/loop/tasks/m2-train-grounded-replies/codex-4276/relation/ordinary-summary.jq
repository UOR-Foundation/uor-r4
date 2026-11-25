def n(xs; f): [xs[]|select(f)]|length;
def first_change($old;$new):
    {exact_before:$old.exact_through_eos,exact_after:$new.exact_through_eos,
     before:$old.first_wrong,after:$new.first_wrong,
     origin_before:$old.first_wrong_origin,origin_after:$new.first_wrong_origin,
     shift:(if $old.first_wrong.index!=null and $new.first_wrong.index!=null then
         $new.first_wrong.index - $old.first_wrong.index else null end)};
def arm_stats($arm):
    .rows as $rows |
    ($rows|map(.results[$arm])) as $all |
    {issued:($rows|length), reached:n($all;.reached),
     explicit_defer:n($all;.routing.clause.score.selected.target==0),
     abstained:n($all;.routing.clause.score!=null and .routing.clause.score.selected==null),
     no_binding:n($all;.routing.clause!=null and .routing.clause.score==null),
     relation_admitted:n($all;.routing.clause.score.selected.target==1),
     takes:n($all;.chose_take), explicit_stock_defers:n($all;.explicit_stock_defer),
     exact:n($all;.returned.exact_through_eos),
     source_exact:n($all;.returned.original_source_exact_through_eos),
     first_exact:n($all;.first.exact_through_eos),
     retained:n($all;.reached and .earlier.stop=="eos" and
         .returned.exact_through_eos and .signed_stock_payload_equal),
     retry:n($all;.retry),
     joint_gained:n($rows;.results[$arm].returned.exact_through_eos and (.results.joint.returned.exact_through_eos|not)),
     joint_lost:n($rows;(.results[$arm].returned.exact_through_eos|not) and .results.joint.returned.exact_through_eos),
     first_error_changed:n($rows;.results[$arm].returned.first_wrong!=.results.joint.returned.first_wrong)};
def collisions($arm;$audit;$rows):
    [ $audit.collision_rows[] | .group_rows[] | . as $c |
      select($rows[.id]!=null) |
      .+{reached:$rows[.id].results[$arm].reached,
          selection:$rows[.id].results[$arm].routing.clause,
          first:first_change($rows[.id].results.joint.first;$rows[.id].results[$arm].first),
          returned:first_change($rows[.id].results.joint.returned;$rows[.id].results[$arm].returned)} ];
. as $data |
(INDEX(.rows[];.id)) as $by_id |
{matched:arm_stats("matched"), displaced:arm_stats("displaced"), joint:arm_stats("joint"), signed:arm_stats("signed"),
 grouped_pairs:.grouped_pairs, pooled_pairs:.pooled_pairs,
 known_collisions:{matched:collisions("matched";$matched[0];$by_id),
                   displaced:collisions("displaced";$displaced[0];$by_id)},
 first_wrong_by_id:[.rows[] | . as $row |
    {id, cohort, wrapper, placement, expected_admission,
     changes:(["matched","displaced"]|map(. as $arm |
       {key:$arm,value:{first:first_change($row.results.joint.first;$row.results[$arm].first),
                        returned:first_change($row.results.joint.returned;$row.results[$arm].returned)}})|from_entries)}]}
