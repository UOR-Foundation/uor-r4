include "physical";
include "guard";
include "addresses";
include "job-guard";
(.rows | map(.id)) as $ids |
need(($ids|length)>0 and ($ids|length)==($ids|unique|length);"empty or duplicate planned rows") |
([.rows[]|select(.reached)|.id]) as $reached |
reduce [[$blind[0],"blind"],[$spans[0],"spans"],[$first[0],"first-home"],
        [$pending[0],"pending"],[$rival[0],"rival"],[$opener[0],"opener"],
        [$previous[0],"predecessor"],[$native[0],"native"],[$auth[0],"authenticated"],
        [$wrong[0],"wrong-address"]][] as [$p,$tag] (.; packet($p;$reached;$tag)) |
need(all(.rows|group_by(.pair)[];length==2 and (map(.pending)|sort)==["job","stop"]);
     "each planned pair must contain exactly one two- and three-sentence row") |
([$blind,$spans,$first,$pending,$rival,$opener,$previous,$native,$auth,$wrong]|
  map(.[0].rows|INDEX(.id))) as [$b,$s,$f,$p,$rv,$op,$r,$n,$a,$x] |
$donor[0].stop.suffix as $suffix |
[.rows[] | . as $w | .id as $id |
  reference($b[$id];$s[$id];$f[$id];$p[$id]) |
  opener_reference($w;$rv[$id];$op[$id]) |
  {id,pair,pending,reached,conditions,first_prompt,first_reply,first_stop} as $label |
  if .reached then
    need(($n[$id]|del(.passes[].job_opener_receipt))==$r[$id];
         "native drift relative to frozen #4240 controlled predecessor "+$id) |
    reduce [[ $r[$id],"predecessor"],[$n[$id],"native"],[$a[$id],"authenticated"],[$x[$id],"wrong-address"]][] as [$arm,$name] (.;
      check_row($w;$arm) |
      reduce $arm.passes[] as $attempt (.;
        verify_gate($w;$attempt;$w.pending;$suffix) |
        verify_job($w;$op[$id];$attempt;$name))) |
    compare_job($w;$n[$id];$a[$id];"authenticated") |
    compare_job($w;$n[$id];$x[$id];"wrong-address") |
    $label + {prompt:$w.prompt,expected:[$w.expected[]|tok(.)],copy:$w.copy,sources:$w.sources,
      opener_reference:$op[$id],stock:stock($w),first_period:$w.first_period,home_period:$w.home_period,third_period:$w.third_period,
      arms:{predecessor:full_arm($w;$op[$id];$r[$id];"predecessor"),
        native:full_arm($w;$op[$id];$n[$id];"native"),
        authenticated:full_arm($w;$op[$id];$a[$id];"authenticated"),
        "wrong-address":full_arm($w;$op[$id];$x[$id];"wrong-address")},
      control:{authenticated:guard_report($n[$id];$a[$id]),"wrong-address":guard_report($n[$id];$x[$id])}}
  else $label end]
