def n(f): map(select(f))|length;
def change($old; $new):
  if $old.exact then (if $new.exact then "kept exact" else "lost exact" end)
  elif $new.exact then "became exact"
  elif $new.wrong.offset > $old.wrong.offset then "later"
  elif $new.wrong.offset < $old.wrong.offset then "earlier"
  elif $new.wrong.actual != $old.wrong.actual or $new.wrong.expected != $old.wrong.expected then "different ID at same offset"
  else "same error" end;
def histogram: group_by(.) | map({value:.[0],count:length});
def tally($refs):
  . as $rows | group_by(.pair) as $pairs
  | {replies:length, reached:n(.reached), retried:n(.retry),
     exact_stop_first_with_retry:n(.completion=="stop" and .retry and .first.exact),
     exact_stop_kept:n(.completion=="stop" and .retry and .first.exact and .returned.exact),
     exact_new_stops:n(.completion=="stop" and .retry and (.first.exact|not) and .returned.exact),
     first_and_returned:[
       ["first","returned"][] as $p |
       {phase:$p, exact:$rows|n(.[$p].exact),
        stops:$rows|n(.completion=="stop" and .[$p].exact),
        repeats:$rows|n(.completion=="continue" and .[$p].exact),
        steps:($rows|map(.[$p].steps)|add),
        pairs:($pairs|n(length==2 and (map(.completion)|sort)==["continue","stop"]
            and (map(.expected_text)|unique|length)==2 and all(.[];.[$p].exact))),
        wrong:($rows|map(.[$p].wrong|select(.!=null)|{offset,expected,actual,reason})|histogram),
        movement:($rows|map(. as $row|change($refs[$row.id][$p];$row[$p]))|histogram),
        correct_first_is:($rows|n(.expected_first_ids[2]==435 and .[$p].first_ids[:3]==.expected_first_ids[:3])),
        intact_home_releases:($rows|n(.[$p].home_release.intact==true and .[$p].copies[1].physical_through_period==true))}
     ]};
($baseline|INDEX(.id)) as $peers |
if (map(.id)|sort)!=($baseline|map(.id)|sort) then error("comparison coverage mismatch") else
  {all:tally($peers),order:(group_by(.order)|map({order:.[0].order}+tally($peers)))}
end
