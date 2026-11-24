include "physical";
include "references";
include "value";
index_references as $checked |
($checked | map(.reference | select(.reached) | verify_value_reference(.) |
    {id,pair,first_token:.sources.job.ids[0],
     job:(.sources.job|{start,period,ids:(.ids+[16])}),
     home:(.sources.home|{start,period,ids:(.ids+[16])}),
     first_value_reply_offset:value_slot(.),second_value_reply_offset:(value_slot(.)+1) })) as $independent |
([$independent[]|[(.job.ids|length),(.home.ids|length)]]|unique) as $lengths |
([$independent[].first_token]|unique|length) as $colors |
need($value[0]=={attempted:($checked|length),reached:($independent|length),distinct_color_codes:$colors,
                length_combinations:$lengths,rows:$independent};
     "value sidecar disagrees with independent tape and interval reconstruction") |
{rows:($checked|length),reached:($independent|length),
 pairs:([$checked[].reference.pair]|unique|length),
 facts:([$checked[].reference.conditions.fact]|unique|length),
 families:([$checked[].reference.conditions.family]|unique|length),
 distinct_color_codes:$colors,length_combinations:$lengths,
 unequal_length_rows:([$independent[]|select((.job.ids|length)!=(.home.ids|length))]|length)}
