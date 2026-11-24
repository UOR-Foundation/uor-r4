include "physical";
include "guard";
include "job-guard";
include "successor";
include "reference";
include "verify";
include "value";

($refs[0].rows|INDEX(.id)) as $refs |
($old[0].rows|INDEX(.id)) as $opens |
($rival[0].rows|INDEX(.id)) as $rivals |
([$prior,$native,$stop,$home]|map(.[0].rows|INDEX(.id))) as [$p,$n,$s,$h] |
(.rows|map(.id)) as $ids |
reduce [[$prior[0],"predecessor"],[$native[0],"native"],[$stop[0],"stop"],[$home[0],"home"]][] as [$raw,$arm]
  (.;packet($raw;$ids;$arm)) |
[.rows[] | .id as $id | $refs[$id] as $w |
  successor_reference($w;$opens[$id];$rivals[$id]) as $ref |
  reduce [[$p[$id],"predecessor"],[$n[$id],"native"],[$s[$id],"stop"],[$h[$id],"home"]][] as [$raw,$arm] (.;
    check_attempts($w;$raw) |
    reduce $raw.passes[] as $p (.;
      verify_gate($w;$p;$w.pending;$donor[0].stop.suffix) |
      verify_job($w;$opens[$id];$p;"authenticated") |
      verify_successor($w;$ref;$p;"authenticated") |
      if $w.pending=="stop" then
        need($p.third_job_action_receipt==null;"early earlier-STOP focus "+$id) |
        verify_value($w;$ref;$p;"job")
      else verify_third($w;$ref;$p;$arm) end)) |
  if $w.pending=="stop" then
    need(all([$n[$id],$s[$id],$h[$id]][];drop_third_row==$p[$id]);"earlier STOP changed "+$id) |
    {id:$id,role:$w.pending}
  else
    reduce [[$n[$id],"native"],[$s[$id],"stop"],[$h[$id],"home"]][] as [$raw,$arm]
      (.;compare_attempts($w;$p[$id];$raw;$arm)) |
    $s[$id].passes[0].third_job_action_receipt as $stop_read |
    $h[$id].passes[0].third_job_action_receipt as $home_read |
    need($stop_read.placements==$home_read.placements and
         $stop_read.ordinary==$home_read.ordinary;
         "supplied choices do not share the same row support/ordinary lookup "+$id) |
    {id:$id,role:$w.pending,third:$w.third_period,
     stop:($stop_read|{emitted,selected_row_origin,terminal}),home:($home_read|{emitted,selected_row_origin,terminal,next_lookup}),
     cap_states:[$p[$id],$n[$id],$s[$id],$h[$id]]|map(.passes[0]|
       {terminal,steps:(.steps|length),released:.steps[$w.third_period].release_armed,receipt:(.third_job_action_receipt!=null)})}
  end]
