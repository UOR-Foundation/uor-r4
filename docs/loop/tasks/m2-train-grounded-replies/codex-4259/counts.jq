def n(f): map(select(f))|length;
def tally($rows; $p):
  ($rows | group_by(.pair)) as $pairs |
  {exact:($rows|n(.[$p].exact)),stops:($rows|n(.completion=="stop" and .[$p].exact)),
   fourths:($rows|n(.completion=="home" and .[$p].exact)),
   pairs:($pairs|n(length==2 and (map(.completion)|sort)==["home","stop"] and
              (map(.expected_text)|unique|length)==2 and all(.[]; .[$p].exact))),
   total_steps:($rows|map(.[$p].steps)|add),
   source_entered:($rows|n(.[$p].third.entry=="exact")),
   cursor_through_period:($rows|n(.[$p].third.through_period==true)),
   fourth_cursor:($rows|n(.completion=="home" and .[$p].fourth.through_period==true)),
   receipts:($rows|map(.[$p]|[.entry.decision,.entry.reason,.release.decision,.release.reason])|group_by(.)|map({reading:.[0],n:length})),
   termination:($rows|map(.[$p].stop)|group_by(.)|map({reason:.[0],n:length})),
   first_errors:($rows|map(select(.[$p].wrong!=null)|[.completion,.[$p].wrong.offset,.[$p].wrong.expected,.[$p].wrong.actual,
          .[$p].wrong.expected_piece,.[$p].wrong.actual_piece,.[$p].wrong.reason])|group_by(.)|map({error:.[0],n:length}))};
def table:
  . as $rows|{n:length,retries:n(.retry),reached:n(.reached),
    exact_first_retried:n(.first.exact and .retry),exact_kept:n(.first.exact and .retry and .returned.exact),
    exact_stop_retried:n(.completion=="stop" and .first.exact and .retry),
    exact_stops_kept:n(.completion=="stop" and .first.exact and .retry and .returned.exact),
    first:tally($rows;"first"),returned:tally($rows;"returned")};
{total:table,by_order:(group_by(.order)|map({order:.[0].order,metrics:table})),
 by_request:(group_by(.completion)|map({completion:.[0].completion,metrics:table}))}
