def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def stats($a;$p):
 {arm:$a,pass:(if $p==0 then "first" else "returned" end),rows:length,exact:n(.[$a][$p].exact),
  stops:n(.intent=="stop" and .[$a][$p].exact),continues:n(.intent=="continue" and .[$a][$p].exact),
  pairs:(group_by(.pair)|n(length==2 and all(.[];.[$a][$p].exact))),
  eos:n(.[$a][$p].terminal=="eos"),retried:n((.[$a]|length)>1),armed:n(.[$a][$p].copy_armed),
  full_value:n(.[$a][$p].value_through_period),authenticated_span:n(.[$a][$p].physical_complete),
  releases:n(.[$a][$p].copy_release!=null),release_sources:([.[]|.[$a][$p].copy_release|select(.)|.source]|hist),
  wrong:([.[]|.[$a][$p].first_wrong|select(.)|[.index,.expected,.actual]]|hist),
  error_from_period:([.[]|.[$a][$p]|select(.first_wrong!=null)|.relative_to_period]|hist),
  movement:([.[]|.advance[$p].first_wrong.index as $x|.[$a][$p].first_wrong.index as $y|
    if $x==null and $y==null then "both_exact" elif $x==null then "regression" elif $y==null then "recovered" else $y-$x end]|hist)};
def table:[("advance","persistent") as $a|(0,-1) as $p|stats($a;$p)];
def witness: {exact,terminal,value_index,source_period,expected_span,span,copy_release,released_into,expected_after,first_wrong,first_unresolved};
{all:table,endings:(group_by(.ending)|map({ending:.[0].ending,results:table})),
 release:(group_by([.ending,.intent])|map({ending:.[0].ending,intent:.[0].intent,
  decisions:([.[]|.persistent[0]|select(.copy_release!=null)|[.after_period.incoming_cursor==.source_period,
   .after_period.action,.after_period.entry,.after_period.emitted,.after_period.source,.expected_after]]|hist)})),
 witnesses:(sort_by(.pair,.intent)|group_by([.ending,.intent,.advance[0].exact,.persistent[0].exact,.persistent[-1].exact,.persistent[0].source_period])|
 map(first|{id,pair,ending,intent,advance:(.advance|map(witness)),persistent:(.persistent|map(witness))}))}
