($conditions[0]|INDEX(.id)) as $c|($scores[0]|INDEX(.id)) as $s|
[.[]|. as $row|$s[.id] as $r|select($r.cohort=="bound" and $r.wrong!=null)|
 $c[.id].clauses[0] as $clause|$r.gate as $i|.baseline.passes[-1].steps as $steps|$steps[$i] as $next|$steps[$i-1] as $period|
 {id,gate:$i,period_source:$period.source,next_source:$next.source,cursor:$next.incoming_cursor,form:$next.form,
  entry:$next.entry,actual:$next.emitted,read:$r.read,outcome:$r.outcome,branch:$r.branch,first_wrong:$r.wrong,
  origin:$clause.activity,original_clause_start:$clause.spans.clause.token_range[0],retried:$r.retried,
  copied_first_user_clause:($r.wrong[0]==$i and $next.source!=null and $next.source==$period.source+1
    and $next.source==$clause.spans.clause.token_range[0] and $row.prompt[$next.source]==$next.emitted),
  is_next_address_lookup:($next.incoming_cursor==$period.source and $next.lookup_cursor==$period.source
    and $next.source==$period.source+1 and $next.stock_source==$next.source and $next.stock_token==$next.emitted),
  later_missing_live:($r.wrong[0]>$i and $r.wrong[1]==2097 and $r.wrong[2]==null)
 }] as $rows |
($rows|map(select(.copied_first_user_clause))) as $echo|
{failed:($rows|length),at_release:($rows|map(select(.first_wrong[0]==.gate))|length),post_release_missing_live:($rows|map(select(.later_missing_live))|length),
 direct_copy:($echo|length),matching_stock_successor:($echo|map(select(.is_next_address_lookup))|length),
 direct_by_branch:($echo|group_by([.branch,.read,.retried,.form,.entry])|map({branch:.[0].branch,read:.[0].read,
  retried:.[0].retried,form:.[0].form,entry:.[0].entry,rows:length})),
 origin:($echo|group_by(.origin)|map({source:.[0].origin,n:length})),
 other_release_errors:($rows|map(select((.copied_first_user_clause|not) and .first_wrong[0]==.gate))|
   group_by([.actual,.outcome,.read])|map({actual:.[0].actual,outcome:.[0].outcome,read:.[0].read,n:length})),
 example:(first($echo[]|select(.read==true))//null)}
