# First proposed token and offset in self-fed generation relative to identity.
def wrong($got;$want):
  ([range([($got|length),($want|length)]|max) as $i | select($got[$i]!=$want[$i]) | $i][0]) as $i |
  if $i==null then null else {position:($i+1),expected:$want[$i],observed:$got[$i]} end;
.rows as $rows |
[$rows[] | . as $row | $truth[.id] as $t |
  ($rows[]|select(.id==$row.id and .direction==$row.direction and .arm=="identity")) as $base |
  (if .direction=="recipient" then $t.recipient_answer else $t.donor_answer end) as $target |
  wrong($row.generated;$target) as $err | wrong($base.generated;$target) as $old |
  {id,direction,arm,reply_changed:($row.generated!=$base.generated),first_winner_changed:($row.generated[0]!=$base.generated[0]),
   position_changed:($err.position!=$old.position),before:$old,after:$err}] |
group_by(.arm)|map({key:.[0].arm,value:{
  changed_replies:(map(select(.reply_changed))|length),changed_first_winner:(map(select(.first_winner_changed))|length),
  moved_first_errors:map(select(.position_changed)|{id,direction,before,after})}})|from_entries
