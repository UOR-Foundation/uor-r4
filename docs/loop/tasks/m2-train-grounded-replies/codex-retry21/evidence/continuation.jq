($g[0].rows|INDEX(.id)) as $gold | ($records|INDEX(.id)) as $captured | [.[] as $p | $gold[$p.id] as $r | select($r.intent=="continue") |
 ($captured[$p.id].transcript|fromjson|.turns[0]) as $first |
 {id:$p.id,wording:$r.wording,boundary:$r.boundary,job:$r.job,home:$r.home,
 home_lookup:$p.home.passes[-1].form_lookup.outcome, home_next:$p.home.reply[$r.boundary],
 ordinary_lookup:$p.baseline.passes[-1].form_lookup.outcome, ordinary_next:$p.baseline.reply[$r.boundary],
 ordinary_first:$r.baseline.first,ordinary_actual:$r.baseline.actual_piece,ordinary_expected:$r.baseline.expected_piece,
 first_home_value_step:(if $r.baseline.boundary_correct then $p.baseline.steps[$r.baseline.first]|. as $step | ($first.prompt_ids|length) as $start |
    {index,form,entry,source,emitted,action,from_first_assistant:(.source >= $start and .source < ($start+($first.reply_ids|length)) and $first.reply_ids[.source-$start]==.emitted)} else null end)}]
