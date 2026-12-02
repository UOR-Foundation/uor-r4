def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
def count_if(f): map(select(f))|length;
def compare($name;$other):
 ($other|INDEX(.id)) as $index|
 [$off[0][] as $o|$index[$o.id] as $t|
  if $t.id!=$o.id then error("missing ID") else . end |
  {id:$o.id,intent:$o.intent,pair:$o.pair,anchor:$o.anchor,
   changed:($o.returned!=$t.returned),first_same:($o.first_pass==$t.first_pass),stopped_retry:($o.discarded and ($t.discarded|not)),
   delta:(if $t.returned.offset==null or $o.returned.offset==null then null else $t.returned.offset-$o.returned.offset end),
   exact:$t.exact_returned, text:$t.through_text_returned}] as $r |
 {policy:$name,by_intent:($r|group_by(.intent)|map({intent:.[0].intent,n:length,changed:count_if(.changed),first_same:count_if(.first_same),
  stopped_retry:count_if(.stopped_retry),delta:freq(.delta),exact:count_if(.exact),text:count_if(.text)})),
  pairs:($r|group_by(.pair)|{n:length,near_and_stop:count_if(all(.[]|select(.intent!="away");.exact)),away_and_stop:count_if(all(.[]|select(.intent!="near");.exact)),triples:count_if(all(.[];.exact))})};
[compare("off";$off[0]),compare("verified";$verified[0]),compare("absent";$absent[0]),compare("wrong-address";$wrong[0])]
