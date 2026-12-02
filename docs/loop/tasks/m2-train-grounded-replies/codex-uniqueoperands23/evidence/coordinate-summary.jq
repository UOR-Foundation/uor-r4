def n(f):map(select(f))|length;
def hist:group_by(.)|map({v:.[0],n:length});
def stats:{n:length,accepted:n(.scope!=null),known:n(.truth!=null),operative:n(.read!=null),scanned:n(.raw!=[]),
 full_source_set:n(.source_set_match),status:map(.status)|hist,counts:map(.counts)|hist,
 unique_right:n(.right.referent!=null and .selected==.right),
 unique_foil:n(.wrong.referent!=null and .selected==.wrong),
 abstained:n(.selected.referent==null and .selected.relation==null),
 repeated_values:n((.raw|map(.value)|unique|length)<(.raw|length))};
{groups:(group_by(.cohort)|map({k:.[0].cohort,result:stats})),bound:(map(select(.cohort=="bound"))|stats),
 discrepancies:map(select(.source_set_match|not)|{id,cohort,status,expected,raw}),
 examples:(map(select((.counts[0]>1 or .counts[1]>1)))|group_by(.cohort)|map(first))}
