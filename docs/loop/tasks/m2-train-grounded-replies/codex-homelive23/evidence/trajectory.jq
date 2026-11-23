def n(f): map(select(f))|length;
def group(f):group_by(f)|map({k:(.[0]|f),n:length});
map(INDEX(.id)) as [$base,$auth,$wrong] |
[$base[] as $r | $auth[$r.id] as $a | $wrong[$r.id] as $w |
 ($r.passes[-1]) as $b | ($a.passes[-1]) as $x | ($w.passes[-1]) as $v |
 {id:$r.id,terminal:$r.stop,owed:$r.owed,order:$r.order,home:$r.home,assistant:$r.assistant,gate:$b.gate,
 base:$b,auth:$x,wrong:$v,missing:($b.opened and $b.wrong!=null and $b.wrong[0]==$b.gate+1 and $b.wrong[1:]==[2097,null])}] as $rows |
{missing_baseline:($rows|map(select(.missing))|
 {n:length,live:n(.auth.live),from_assistant:n(.auth.assistant_live),in_word:n(.auth.in_word),home_entry:n(.auth.entered),home_period:n(.auth.copied),
  physical:n(.auth.physical),rival_exact:n(.wrong.physical),movement:group([.base.wrong,.auth.wrong,.wrong.wrong])}),
 auth_first_errors:($rows|map(select(.terminal=="home" and .auth.wrong!=null))|
 group([.auth.wrong[1:],(.auth.wrong[0]-.auth.gate)])),
 native_passing_home:($rows|map(select(.terminal=="home" and .base.physical))|
 {n:length,retained:n(.auth.physical),regressed:n(.auth.physical|not)}),
 witness:[first($rows[]|select(.missing and .auth.assistant_live)),first($rows[]|select(.base.physical and (.auth.physical|not))),
  first($rows[]|select(.terminal=="home" and .auth.copied)),first($rows[]|select(.terminal=="home" and .auth.live and (.auth.entered|not))) ]|map(select(.!=null))|unique_by(.id)}
