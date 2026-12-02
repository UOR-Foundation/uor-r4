def first_error($row):
  if $row.returned.exact == true then null
  else $row.returned.first_error // $row.unreached_error // error("unscored positive row")
  end;
def status($b; $a):
  if $b==null and $a==null then "remained_exact"
  elif $b==null then "lost_exact"
  elif $a==null then "gained_exact"
  elif $b.offset<$a.offset then "later"
  elif $b.offset>$a.offset then "earlier"
  elif $b==$a then "same_offset_and_error"
  else "same_offset_different_error" end;
def counts($rows; f): $rows|group_by(f)|map({key:(.[0]|f),rows:length})|sort_by(-.rows);
def work($rows):
  {issued:($rows|length),first_exact:([$rows[]|select(.first.exact)]|length),
   returned_exact:([$rows[]|select(.returned.exact)]|length),
   returned_authenticated:([$rows[]|select(.returned.exact_authenticated)]|length),
   retries:([$rows[]|select(.retry)]|length),
   returned_steps:([$rows[]|.returned.steps//0]|add//0),
   executed_answer_steps:([$rows[]|(.first.steps//0)+ (if .retry then .returned.steps//0 else 0 end)]|add//0),
   earlier_turn_steps:([$rows[]|((.earlier.first_steps//0)+(.earlier.retry_steps//0))]|add//0)};
[$before[0][]|select(.expected_admission=="take")] as $old |
[$after[0][]|select(.expected_admission=="take")] as $new |
INDEX($new[];.id) as $ix |
if ($old|length)!=256 or ($new|length)!=256 or ($ix|length)!=256 or
  ($old|map(.id)|sort)!=($ix|keys) then error("positive enrollment mismatch") else . end |
[$old[]|. as $b|$ix[$b.id] as $a |
 if $b.target!=$a.target then error("target drift") else . end |
 first_error($b) as $be | first_error($a) as $ae |
 {id:$b.id,family:$b.family,pair:$b.pair,kind:$b.kind,first_role:$b.expected_first_role,
  completion:$b.completion,before:$be,after:$ae,change:status($be;$ae)}] as $moves |
{work_before:work($old),work_after:work($new),changes:counts($moves;.change),
 movements:counts($moves;[.before,.after]),by_family:($moves|group_by(.family)|
 map({family:.[0].family,changes:counts(.;.change)})),rows:$moves}
