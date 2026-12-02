# Analyze the recorded native pair scores. Use doubled integer numerators.
[.[]|select(.event=="contrast")]|group_by([.write_sign,.query_sign])|map(
  .[0] as $first | group_by(.id[:3]) | map(sort_by(.id[3]) |
    if length!=2 or .[0].id[3]!=0 or .[1].id[3]!=1 then error("missing paired questions") else . end |
    {context:.[0].id[:3],mA:.[0].margin,mB:.[1].margin,
     interaction_twice:(.[0].margin+.[1].margin),shared_bias_twice:(.[0].margin-.[1].margin)}) as $rows |
  {write_sign:$first.write_sign,query_sign:$first.query_sign,
   strictly_correct:([$rows[]|select(.mA>0 and .mB>0)]|length),
   both_wrong:([$rows[]|select(.mA<0 and .mB<0)]|length),
   fixed_source_choice:([$rows[]|select(.mA*.mB<0)]|length),
   positive_interaction:([$rows[]|select(.interaction_twice>0)]|length),
   context_offsets_can_satisfy_both_on_integers:([$rows[]|select(.interaction_twice>=2)]|length),
   median_interaction_twice:([$rows[].interaction_twice]|sort|((.[13]+.[14])/2)),
   median_absolute_shared_bias_twice:([$rows[].shared_bias_twice|fabs]|sort|((.[13]+.[14])/2)),contexts:$rows})
