def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
map(map(select(.cohort=="bound")) | group_by([.block,.carrier,.relation,.target,.placement]) | map(sort_by(.sign) |
 if map(.sign)!=["omit","repeat"] or (map(.outcome)|unique|length)!=1 then error("unmatched action sign pair") else . end |
 . as [$omit,$repeat]|
 {arm:$omit.arm,carrier:$omit.carrier,relation:$omit.relation,target:$omit.target,applies:($omit.outcome=="applies"),
  both_command:($omit.command and $repeat.command),read:map(.read),truth:map(.applied),
  requested_signs:($omit.read==false and $repeat.read==true),
  both_false:($omit.applied==false and $repeat.applied==false and $omit.read==null and $repeat.read==null),
  first:map(.wrong),both_exact:($omit.exact and $repeat.exact)}) )|add|
 group_by([.arm,.carrier,.relation])|map({arm:.[0].arm,carrier:.[0].carrier,relation:.[0].relation,
 pairs:length,applicable:n(.applies),both_present:n(.both_command),
 signed_in_order:n(.applies and .requested_signs),verified_false:n((.applies|not) and .both_false),
 inverted:n(.read==[true,false]),both_exact:n(.both_exact)})
