def hist: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def decision:
  .form_lookup as $l | if $l==null then null else
    ([$l.rows[]|select(.stage=="answer")]) as $rows |
    {index:$l.index,state:$l.state,outcome:$l.outcome,winner:$l.winner,
     cursor:$l.lookup_cursor,incoming:$l.incoming_cursor,home_present:$l.home_already_present,
     original_forms:$l.original_forms,forms:$l.forms,empty:$l.empty_read,
     missed_before:$l.missed_before,missed_after:$l.missed_after_forms,
     emitted:(.steps[$l.index].emitted),source:(.steps[$l.index].source),
     row_counts:($rows|group_by(.tier)|map({key:.[0].tier,value:{consulted:length,present:(map(select(.present))|length)}})|from_entries),
     eligible_slots:([$rows[].entries[].status]|hist)}
  end;
($grades[0].rows|INDEX(.id)) as $g |
map(. as $p | $g[.id] as $r |
  {id:$p.id,pair_id:$r.pair_id,intent:$r.intent,wording:$r.wording,boundary:$r.boundary,
   expected:$r.boundary_expected,correct_state:$r.correct_state,swapped_state:$r.swapped_state,
   correct_changed:($p.baseline.reply!=$p[$r.correct_state].reply),
   swapped_changed:($p.baseline.reply!=$p[$r.swapped_state].reply),
   state_sensitive:($p.home.reply!=$p.nothing.reply)} +
  (reduce ["baseline","nothing","home"][] as $a ({};
      .[$a]=[$p[$a].passes[]|{discarded,terminal,lookup:decision}])))
