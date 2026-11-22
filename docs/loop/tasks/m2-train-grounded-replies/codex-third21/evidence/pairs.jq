def read($row):
  $row.passes[-1] as $p |
  {arm:$row.raw_policy,returned:($p.grade|{first,wanted,got,exact,terminal}),
   boundary:$p.boundary,action:($p.observed|if .==null then null else {emitted,source,form,kind} end),
   next:($p.after[0]|if .==null then null else {emitted,source,form,kind} end),fourth_prefix:$p.correct_fourth_prefix,
   fourth_source_run:$p.fourth_source_run,first_pass:$row.passes[0].grade,passes:($row.passes|length)};
($sn[0]|INDEX(.id)) as $nothing|($sh[0]|INDEX(.id)) as $home|
($pn[0]|INDEX(.id)) as $eos|($ph[0]|INDEX(.id)) as $opening|
[$native[0][]|. as $base|.id as $id|
 {id:$id,pair,wording,intent,job,home,third_boundary,arms:{
 native:read($base),stored_correct:read(if .intent=="stop" then $nothing[$id] else $home[$id] end),
 stored_swapped:read(if .intent=="stop" then $home[$id] else $nothing[$id] end),
 populated_correct:read(if .intent=="stop" then $eos[$id] else $opening[$id] end),
 populated_swapped:read(if .intent=="stop" then $opening[$id] else $eos[$id] end)}}]
|group_by(.pair)|map(INDEX(.intent))
