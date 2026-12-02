include "physical";
include "guard";
include "job-guard";
include "successor";
include "references";
include "value";

([.rows[]|select(.reached)|.id]) as $reached |
reduce [[$predecessor[0],"predecessor"],[$native[0],"native"],[$job[0],"job"],[$home[0],"home"]][] as [$raw,$name]
  (.; packet($raw;$reached;$name)) |
index_references |
([$predecessor,$native,$job,$home]|map(.[0].rows|INDEX(.id))) as [$p,$n,$j,$h] |
$donor[0].stop.suffix as $suffix |
[.[] | .reference as $w | .opener as $old | .successor as $ref | $w.id as $id |
  ($w|{id,pair,pending,reached,conditions,first_prompt,first_reply,first_stop}) as $label |
  if $w.reached then
    verify_value_reference($w) |
    need(($n[$id]|without_value_row)==$p[$id];"native drift from frozen #4244 "+$id) |
    reduce [[$p[$id],"predecessor"],[$n[$id],"native"],[$j[$id],"job"],[$h[$id],"home"]][] as [$raw,$name] (.;
      check_row($w;$raw) |
      verify_retry($w;$raw) |
      reduce $raw.passes[] as $pass (.;
        verify_gate($w;$pass;$w.pending;$suffix) |
        verify_job($w;$old;$pass;"authenticated") |
        verify_successor($w;$ref;$pass;"authenticated") |
        verify_value($w;$ref;$pass;$name))) |
    compare_value($w;$p[$id];$j[$id];"job") |
    compare_value($w;$p[$id];$h[$id];"home") |
    $label + ($w|{prompt,copy,sources,first_period,home_period,third_period}) +
      {expected:[$w.expected[]|tok(.)],stock:stock($w),opener_reference:$old,successor_reference:$ref,
       arms:{predecessor:value_arm($w;$old;$ref;$p[$id];"predecessor"),
         native:value_arm($w;$old;$ref;$n[$id];"native"),
         job:value_arm($w;$old;$ref;$j[$id];"job"),
         home:value_arm($w;$old;$ref;$h[$id];"home")},
       control:{job:guard_report($n[$id];$j[$id]),home:guard_report($n[$id];$h[$id])}}
  else $label end]
