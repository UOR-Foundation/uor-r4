include "physical";
include "guard";
include "job-guard";
include "successor";
include "reference";
include "observations";
include "verify";

([.rows[]|select(.reached)|.id]) as $ready |
reduce [[$predecessor[0],"predecessor"],[$native[0],"native"],[$stop[0],"stop"],[$home[0],"home"]][] as [$raw,$arm]
  (.;packet($raw;$ready;$arm)) |
read_references |
([$predecessor,$native,$stop,$home]|map(.[0].rows|INDEX(.id))) as [$p,$n,$s,$h] |
$donor[0].stop.suffix as $suffix |
[.[] | .reference as $w | .original as $g | .opener as $old | .successor as $ref | $w.id as $id |
  ($w|{id,pair,pending,release_action,reached,conditions,first_prompt,first_reply,first_stop}) as $label |
  if $w.reached then
    reduce [[$p[$id],"predecessor"],[$n[$id],"native"],[$s[$id],"stop"],[$h[$id],"home"]][] as [$raw,$name] (.;
      check_attempts($w;$raw) |
      reduce $raw.passes[] as $pass (.;
        verify_gate($w;$pass;"job";$suffix) |
        verify_job($w;$old;$pass;"authenticated") |
        verify_successor($w;$ref;$pass;"authenticated") |
        verify_third($w;$ref;$pass;$name))) |
    reduce [[$n[$id],"native"],[$s[$id],"stop"],[$h[$id],"home"]][] as [$raw,$name] (.;
      compare_attempts($w;$p[$id];$raw;$name)) |
    ([($s[$id].passes|length),($h[$id].passes|length)]|min) as $matched |
    need(all(range($matched); . as $i |
      $s[$id].passes[$i].third_job_action_receipt as $stop_read |
      $h[$id].passes[$i].third_job_action_receipt as $home_read |
      $stop_read.placements==$home_read.placements and $stop_read.ordinary==$home_read.ordinary);
      "constant arms differ in pre-action rows or ordinary lookup "+$id) |
    {predecessor:arm_score($w;$g;$p[$id];"predecessor"),native:arm_score($w;$g;$n[$id];"native"),
     stop:arm_score($w;$g;$s[$id];"stop"),home:arm_score($w;$g;$h[$id];"home")} as $arms |
    $label + ($w|{prompt,sources,first_period,home_period,third_period,fourth_period}) +
    {expected:[$g.expected[]|tok(.)],expected_ids:$g.expected,expected_sources:$g.copy,
      stock:stock_score($w;$g),arms:($arms+{correct:$arms[$w.release_action],
        swapped:$arms[if $w.release_action=="stop" then "home" else "stop" end]})}
  else $label end]
