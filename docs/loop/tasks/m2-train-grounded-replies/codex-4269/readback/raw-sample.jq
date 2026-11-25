# Cross-check learned and saved lanes directly against their integer positions,
# including same-token physical origin at each reference copy position.
def check($ok;$why): if $ok then . else error($why) end;
def addr: if .==4294967295 then null else . end;
def lane($turn):
  if $turn.role_action_trace!=null and $turn.role_action_trace.fallback==false then
    {rows:$turn.role_action_trace.steps, token_column:3, source_column:4}
  else
    {rows:($turn.question_reader_trace.retry // $turn.question_reader_trace.first),
     token_column:22,source_column:21}
  end;
INDEX($grades[0][];.id) as $grade |
INDEX($refs[0][];.id) as $refs_by_id |
[$raw[] | .id as $id | .record.turns[1] as $turn |
 $grade[$id] as $g | $refs_by_id[$id] as $ref |
 check($g.reached==($turn!=null); "raw reach mismatch for "+$id) |
 if $turn==null then {id:$id,reached:false}
 else
   lane($turn) as $lane | [$lane.rows[].words[$lane.token_column]] as $tokens |
   check($tokens==$g.returned.ids and $tokens==$turn.reply_ids and $turn.stop==$g.returned.stop;
     "raw returned ids or stop mismatch for "+$id) |
   (($g.earlier.prompt|length)+($g.earlier.ids|length)) as $base |
   check(all($ref.units[]?; . as $u |
      ($base+$u.source_start) as $source |
      ($u.output_start+($u.opener|length)) as $out |
      $turn.prompt_ids[$source:$source+($u.body|length)]==$u.body and
      all(range(0;$u.body|length); . as $i |
        $lane.rows[$out+$i].words as $words |
        ($words[$lane.source_column]|addr)==
          (first($g.returned.units[] | select(.output_at==$u.output_start) | .source_entries[$i].read.source))
        and $words[$lane.token_column]==
          (first($g.returned.units[] | select(.output_at==$u.output_start) | .source_entries[$i].read.token))));
     "raw source column mismatch for "+$id) |
   {id:$id,reached:true,returned_tokens:($tokens|length),
    direct_source_checks:([$ref.units[]?.body[]]|length)}
 end]
