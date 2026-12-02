include "physical";
include "guard";
include "job-guard";
include "successor";
include "references";
include "value";

index_references as $checked |
($checked|map(.reference|select(.reached)|.id)) as $ids |
packet($raw[0];$ids;"archived #4244 authenticated writer") |
($raw[0].rows|INDEX(.id)) as $rows |
[ $checked[] |
  .reference as $w | .opener as $old | .successor as $ref |
  verify_value_reference($w) |
  $rows[$w.id] as $x |
  check_row($w;$x) |
  verify_retry($w;$x) |
  [$x.passes[] |
   verify_gate($w;.;$w.pending;$donor[0].stop.suffix) |
   verify_job($w;$old;.;"authenticated") |
   verify_successor($w;$ref;.;"authenticated") |
   verify_value($w;$ref;.;"predecessor") |
   value_score($w;$old;$ref;.)] as $passes |
  {id:$w.id,pair:$w.pair,pending:$w.pending,first:$passes[0],returned:$passes[-1]} ] as $graded |
{
  archived_rows:($graded|length),
  verified_stop:([$graded[]|select(.pending=="stop" and .first.original_address_exact and .returned.original_address_exact)]|length),
  real_source_less_collision:([$graded[]|select(.pending=="job" and .first.value.eligible and .returned.value.eligible and
    .first.value.entry.source_less_collision and .returned.value.entry.source_less_collision and
    (.first.value.job.physical|not) and (.returned.value.job.physical|not) and
    (.first.original_address_exact|not) and (.returned.original_address_exact|not))]|length)
}
