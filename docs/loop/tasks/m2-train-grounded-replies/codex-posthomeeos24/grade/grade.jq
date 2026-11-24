include "guard";
include "physical";
(.rows | map(.id)) as $ids |
need(($ids|length)>0 and ($ids|length)==($ids|unique|length);"empty or duplicate planned rows") |
([.rows[]|select(.reached)|.id]) as $reached |
reduce [[$blind[0],"blind"],[$spans[0],"spans"],[$first[0],"first-home"],
        [$pending[0],"correct sidecar"],[$swapped[0],"swapped sidecar"],
        [$previous[0],"predecessor"],[$native[0],"native"],[$correct[0],"correct"],
        [$control[0],"swapped"]][] as [$p,$tag] (.; packet($p;$reached;$tag)) |
need(all(.rows|group_by(.pair)[];length==2 and (map(.pending)|sort)==["job","stop"]);
     "each planned pair must contain exactly one two- and three-sentence row") |
([$blind,$spans,$first,$pending,$swapped,$previous,$native,$correct,$control]|
  map(.[0].rows|INDEX(.id))) as [$b,$s,$f,$p,$o,$r,$n,$c,$x] |
$donor[0].stop.suffix as $suffix |
[.rows[] | . as $w | .id as $id |
  reference($b[$id];$s[$id];$f[$id];$p[$id];$o[$id]) |
  {id,pair,pending,reached,conditions,first_prompt,first_reply,first_stop} as $label |
  if .reached then
    need(($n[$id]|untouched)==$r[$id];"native drift relative to frozen #4239 selected-home writer "+$id) |
    reduce [$r[$id],$n[$id],$c[$id],$x[$id]][] as $arm (.;check_row($w;$arm)) |
    reduce $n[$id].passes[] as $pa (.;verify_gate($w;$pa;null;$suffix)) |
    compare_arm($w;$n[$id];$c[$id];$w.pending;$suffix) |
    compare_arm($w;$n[$id];$x[$id];($w.pending|flip);$suffix) |
    $label + {prompt:$w.prompt,expected:[$w.expected[]|tok(.)],copy:$w.copy,sources:$w.sources,
      stock:stock($w),first_period:$w.first_period,home_period:$w.home_period,third_period:$w.third_period,
      arms:{predecessor:per_arm($w;$r[$id]),native:per_arm($w;$n[$id]),correct:per_arm($w;$c[$id]),swapped:per_arm($w;$x[$id])},
      control:{correct:guard_report($n[$id];$c[$id]),swapped:guard_report($n[$id];$x[$id])}}
  else $label end]
