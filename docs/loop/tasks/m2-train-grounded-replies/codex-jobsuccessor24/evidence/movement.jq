def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($baseline[0]|INDEX(.id)) as $n |
def stage($label):
  [ .[] | select(.action=="job") | . as $cur | $n[.id][$label] as $old | .[$label] as $new |
    {id,pair,locus:[$old.wrong.expected_text,$old.wrong.got_text,$new.wrong.expected_text,$new.wrong.got_text],
     before:$old.wrong.offset,after:$new.wrong.offset,original_exact:$old.exact,now_exact:$new.exact,
     movement:(if $old.wrong==null and $new.wrong==null then "both exact in text"
               elif $old.wrong==null then "new error" elif $new.wrong==null then "recovered text"
               else $new.wrong.offset-$old.wrong.offset end)}] |
    {count:length,change:hist(.movement),token:hist(.locus),offsets:hist([.before,.after])};
{first:stage("first"),returned:stage("returned")}
