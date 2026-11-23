($scores[0]|INDEX(.id)) as $s |
[.[] | . as $row | $s[.id] as $q | $q.passes[-1] as $x |
 select($q.cohort=="bound" and $x.wrong!=null and $x.wrong[2]==null) | .baseline.passes[-1] |
 {id:$row.id,terminal,gate:$x.i,bad:$x.wrong,stop:$q.stop,decision:$x.receipt.decision,
  offset:(.steps|length),last:(.steps[-1]|{action,emitted,form,entry,incoming_cursor,lookup_cursor,source,stock_token,stock_source}),
  exhaustion:(.exhaustion|if type=="object" then . else null end),empty_read}] |
{total:length,by_last:group_by([.last.emitted,.terminal])|map({last:.[0].last.emitted,terminal:.[0].terminal,n:length}),examples:.[0:3]}
