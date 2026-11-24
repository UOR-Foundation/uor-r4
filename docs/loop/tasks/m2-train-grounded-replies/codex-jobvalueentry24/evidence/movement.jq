def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($baseline[0]|INDEX(.id)) as $n |
def stage($when):
  [ .[]|select(.action=="job")|. as $row|$n[.id][$when] as $old | .[$when] as $new |
    {id,pair,before:$old.wrong.offset,after:$new.wrong.offset,
     exp:$new.wrong.expected_text,got:$new.wrong.got_text,
     literal:[$old.literal_exact,$new.literal_exact],source_exact:[$old.physical_exact,$new.physical_exact],
     delta:(if $old.wrong==null and $new.wrong==null then "both exact in text"
            elif $old.wrong==null then "new text error" elif $new.wrong==null then "entire text recovered"
            else $new.wrong.offset-$old.wrong.offset end)}] |
    {n:length,change:hist(.delta),offsets:hist([.before,.after]),new_tokens:hist([.exp,.got]),
     literal:hist(.literal),source_exact:hist(.source_exact)};
{first:stage("first"),returned:stage("returned")}
