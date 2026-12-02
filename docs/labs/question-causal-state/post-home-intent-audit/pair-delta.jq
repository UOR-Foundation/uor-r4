# Join independently graded paired traces to the sealed native cue map.
INDEX($cue[0][];.pair_id) as $cue |
[$grade[0].rows | group_by(.pair_id)[] |
  (INDEX(.[];.intent)) as $p |
  $p.continue.pair_id as $pair |
  $p.continue.arms.baseline.transition as $a | $p.extend.arms.baseline.transition as $b |
  {pair_id:$pair,wording:$p.continue.wording,
   continue_cue_range:$cue[$pair].continue.prompt_token_range,
   extend_cue_range:$cue[$pair].extend.prompt_token_range,
   differing_user_tokens:$cue[$pair].extend.token_ids,
   route_same:($a.form_route==$b.form_route),
   jointly_released:($a.lookup!=null and $b.lookup!=null),
   query_changes:(if $a.lookup!=null and $b.lookup!=null then
     [("history","lookup_cursor","ahead","forms","original_forms","empty_read","reads","state") as $k |
      select($a.lookup[$k]!=$b.lookup[$k])|$k] else null end),
   continue_ahead:$a.lookup.ahead,extend_ahead:$b.lookup.ahead,
   stored_rows_present:([($a.lookup.rows // [])[] , ($b.lookup.rows // [])[] | select(.present)]|length),
   continue_token:$a.first_after_home.emitted,extend_token:$b.first_after_home.emitted,
   continue_source:$a.first_after_home.source,extend_source:$b.first_after_home.source}] |
if length==64 and all(.[];(.differing_user_tokens|length)==22) then . else error("paired cue map incomplete") end
