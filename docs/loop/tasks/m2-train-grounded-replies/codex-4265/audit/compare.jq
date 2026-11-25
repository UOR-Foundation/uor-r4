def shifts($before;$after):
  if $after.reason=="no_second_turn" then "no_second_turn_after"
  elif $before.reason=="no_second_turn" then "reached_second_turn"
  elif $after==null and $before==null then "still_exact"
  elif $after==null then "became_exact"
  elif $before==null then "lost_exact"
  elif $after.offset>$before.offset then "later"
  elif $after.offset<$before.offset then "earlier"
  else "same_offset" end;
def compare($a;$b):
  if ($a|map(.id)|sort)!=($b|map(.id)|sort) then error("unmatched IDs") else . end |
  INDEX($a[];.id) as $base |
  [$b[] as $right | $base[$right.id] as $left |
    {id:$right.id,change:shifts($left.returned_wrong;$right.returned_wrong),
     before:$left.returned_wrong,after:$right.returned_wrong,
     wording:$right.wording,order:$right.order,requested:$right.requested}] as $rows |
  {issued:($rows|length),counts:($rows|group_by(.change)|map({key:.[0].change,value:length})|from_entries),
   transitions:($rows|group_by([.before,.after])|map({before:.[0].before,after:.[0].after,count:length}))};
{stock_to_token:compare($stock;$token),stock_to_joint:compare($stock;$joint),token_to_joint:compare($token;$joint)}
