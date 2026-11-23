[.[] | select(.cohort=="bound") | .passes[-1] as $x |
 {decision:$x.receipt.decision,stop,issued:$x.receipt.final.token,wrong:$x.wrong,gate:$x.i,
  first_error:(if $x.wrong==null then "exact" elif $x.i==null then "no_gate"
   elif $x.wrong[0]<$x.i then "before_period_release" elif $x.wrong[0]==$x.i then "release"
   else "after_release" end)}] |
{stage:group_by(.first_error)|map({stage:.[0].first_error,n:length}),
 errors:(map(select(.wrong!=null))|group_by([.decision,.stop,.first_error,.wrong[1],.wrong[2]])|
 map({decision:.[0].decision,terminal:.[0].stop,stage:.[0].first_error,expected:.[0].wrong[1],observed:.[0].wrong[2],n:length,
 offsets:map(.wrong[0])|unique})),
 missing_live_examples:map(select(.wrong[1]==2097 and .wrong[2]==null))|.[0:2]}
