def hist: group_by(.)|map({value:.[0],n:length});
def counts($a;$p):
 {arm:$a,pass:(if $p==0 then "first" else "retained" end),rows:length,
  fixed_job:([.[]|select(.[$a][$p].fixed_job)]|length),release:([.[]|select(.[$a][$p].release)]|length),
  stop:([.[]|select(.intent=="stop" and .[$a][$p].exact)]|length),
  continue:([.[]|select(.intent=="continue" and .[$a][$p].exact)]|length),
  exact_pairs:(group_by(.pair)|[.[]|select(length==2 and all(.[];.[$a][$p].exact))]|length),
  terminals:([.[]|.[$a][$p].terminal]|hist),entry_cursor:([.[]|.[$a][$p].value_cursor_role]|hist),
  value_source:([.[]|. as $r|.[$a][$p].value|
    if .==null then "no_step" elif .source==null then "none" elif .source==$r.prompt_length+3 then "assistant_value_start"
    elif .source<$r.prompt_length then "prompt" else "other_generated" end]|hist),
  errors:([.[]|.[$a][$p].first_wrong|select(.)|[.relative_to_is,.expected,.actual]]|hist)};
def census: [("native","successor","literal") as $a|(0,-1) as $p|counts($a;$p)];
{overall:census,endings:(group_by(.ending)|map({ending:.[0].ending,arms:census}))}
