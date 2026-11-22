def hist:group_by(.)|map({value:.[0],n:length});
group_by(.ending)|map({ending:.[0].ending,results:[
 ("native","assistant","user") as $a|{arm:$a,
  changes:([.[]|.[$a]|
    {retried:(length>1),first_exact:.[0].exact,returned_exact:.[-1].exact,
     first_wrong:.[0].first_wrong.relative,returned_wrong:.[-1].first_wrong.relative,
     returned_boundary:.[-1].value_source_role}]|hist),
  first_unresolved:([.[]|.[$a][0] as $t|$t.first_unresolved as $m|
    if $m==null then null else {relative_to_value:($m.index-$t.value_index),form:$m.form,entry:$m.entry,reason:$m.reason} end]|hist)}]})
