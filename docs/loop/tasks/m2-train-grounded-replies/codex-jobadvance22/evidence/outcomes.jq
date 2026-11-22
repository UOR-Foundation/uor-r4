def hist:group_by(.)|map({value:.[0],n:length});
def num(f):map(select(f))|length;
def stats($a;$p):
 {arm:$a,pass:(if $p==0 then "first" else "returned" end),rows:length,
 exact:num(.[$a][$p].exact),stop:num(.intent=="stop" and .[$a][$p].exact),
 continue:num(.intent=="continue" and .[$a][$p].exact),
 pairs:(group_by(.pair)|num(length==2 and all(.[];.[$a][$p].exact))),
 eos:num(.[$a][$p].terminal=="eos"),retried:num((.[$a]|length)>1),
 complete_value:num(.[$a][$p].value_through_period),
 target:([.[]|.[$a][$p]|
  if .decision_index==null then "boundary_absent"
  elif .target.source==.expected_user_address then "original_user_entry"
  elif .target.source==(.expected_user_address+1) then "original_user_successor"
  elif .target.source==(.expected_assistant_address+1) then "assistant_successor"
  elif .target.source==null then "none" else "other" end]|hist),
 wrong:([.[]|.[$a][$p].first_wrong|select(.)|[.index,.relative,.expected,.actual]]|hist),
 movements:([.[]|.native[$p].first_wrong.index as $old|.[$a][$p].first_wrong.index as $new|
    if $old==null and $new==null then "both_exact" elif $old==null then "regressed"
    elif $new==null then "recovered" else $new-$old end]|hist)};
def census:[("native","advance") as $a|(0,-1) as $p|stats($a;$p)];
{all:census,endings:(group_by(.ending)|map({ending:.[0].ending,results:census})),
 witnesses:(sort_by(.ending,.pair,.intent)|group_by([.ending,.native[0].first_wrong.relative,.advance[0].first_wrong.relative,.advance[-1].exact])|map(first)|
  map({id,pair,intent,ending,prompt_length,
   native:(.native|map({exact,terminal,decision_index,target,next_lookup,first_wrong,before_retry})),
   advance:(.advance|map({exact,terminal,decision_index,target,next_lookup,first_wrong,before_retry}))}))}
