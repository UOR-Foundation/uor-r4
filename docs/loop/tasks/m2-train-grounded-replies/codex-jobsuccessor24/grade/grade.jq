include "physical";
include "guard";
include "job-guard";
include "successor";

include "references";

([.rows[]|select(.reached)|.id]) as $reached |
reduce [[$previous[0],"predecessor"],[$native[0],"native"],[$auth[0],"authenticated"],[$wrong[0],"wrong-address"]][] as [$raw,$name]
  (.; packet($raw;$reached;$name)) |
index_references |
([$previous,$native,$auth,$wrong]|map(.[0].rows|INDEX(.id))) as [$p,$n,$a,$x] |
$donor[0].stop.suffix as $suffix |
[.[] | .reference as $w | .opener as $old | .successor as $ref | $w.id as $id |
  ($w|{id,pair,pending,reached,conditions,first_prompt,first_reply,first_stop}) as $label |
  if $w.reached then
    need(($n[$id]|inherited_row)==$p[$id];"native drift relative to frozen #4243 "+$id) |
    reduce [[$p[$id],"predecessor"],[$n[$id],"native"],[$a[$id],"authenticated"],[$x[$id],"wrong-address"]][] as [$raw,$name] (.;
      check_row($w;$raw) |
      reduce $raw.passes[] as $attempt (.;
        verify_gate($w;$attempt;$w.pending;$suffix) |
        verify_job($w;$old;$attempt;"authenticated") |
        verify_successor($w;$ref;$attempt;$name))) |
    compare_successor($w;$p[$id];$a[$id];"authenticated") |
    compare_successor($w;$p[$id];$x[$id];"wrong-address") |
    $label + ($w|{prompt,copy,sources,first_period,home_period,third_period}) +
      {expected:[$w.expected[]|tok(.)],stock:stock($w),opener_reference:$old,successor_reference:$ref,
       arms:{predecessor:successor_arm($w;$old;$ref;$p[$id];"predecessor"),
         native:successor_arm($w;$old;$ref;$n[$id];"native"),
         authenticated:successor_arm($w;$old;$ref;$a[$id];"authenticated"),
         "wrong-address":successor_arm($w;$old;$ref;$x[$id];"wrong-address")},
       control:{authenticated:guard_report($n[$id];$a[$id]),"wrong-address":guard_report($n[$id];$x[$id])}}
  else $label end]
