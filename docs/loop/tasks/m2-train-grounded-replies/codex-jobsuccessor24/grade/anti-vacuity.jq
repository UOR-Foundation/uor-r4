# This is a finite grader witness assembled from authenticated archived raw steps.
# It deliberately models a possible complete continuation; it is not model output.
include "physical";
include "guard";
include "addresses";
include "job-guard";
include "successor";
($refs[0].rows|map(select(.pending=="job"))[0]) as $w |
($refs[0].rows|map(select(.pending=="stop"))[0]) as $stop |
($raw[0].rows|INDEX(.id)) as $x |
($old[0].rows|INDEX(.id)) as $o |
($new[0].rows|INDEX(.id)) as $r |
($x[$w.id].passes[0]) as $measured |
($w.home_period+4) as $first_value |
($w.home_period+3) as $connector |
($w.prompt|length) as $assistant |
($measured.steps[$connector] | select(.emitted==435)) as $typed_is |
successor_reference($w;$o[$w.id];$r[$w.id]) as $rival |
($measured | .steps = (.steps[:$connector] + [$typed_is] +
  [ .steps[3:$w.first_period+1][] | .index += ($first_value-3) ] +
  [ $x[$stop.id].passes[0].steps[-1] | .index=$w.third_period+1 ]) |
  .reply = [.steps[].emitted] | .terminal="eos" | .exhaustion=null | .exhaustion_retry=null |
  .mismatch_retry=null | .discarded=false
) as $good |
($good | .steps[$first_value] |=
  (.source=($assistant+3) | .attempt_source=.source | .raw[21]=.source)) as $false_entry |
($good | .steps[$w.third_period] |=
  (.source=($assistant+$w.first_period) | .attempt_source=.source | .raw[21]=.source)) as $false_period |
($good | .steps|=.[0:-1] | .reply|=.[0:-1] | .terminal="cap") as $missing_eos |
($missing_eos | .terminal="eos") as $false_eos |
verify_pass($w;$good) | verify_gate($w;$good;"job";$donor[0].stop.suffix) |
verify_job($w;$o[$w.id];$good;"authenticated") |
verify_successor($w;$rival;$good;"authenticated") |
[["positive",$good],["false_source_same_first_value",$false_entry],["false_source_same_period",$false_period],
 ["missing_eos",$missing_eos]] |
map(. as [$name,$pass] |
  verify_pass($w;$pass) |
  successor_score($w;$o[$w.id];$rival;$pass;"authenticated") |
  {case:$name,literal_exact,exact,authenticated_full_exact,first_wrong_token,first_wrong_copy_source,
   entry:.third.first_original_value,period:.third.original_period,eos:.third.eos}) |
need(.[0].literal_exact and .[0].exact and .[0].authenticated_full_exact and
     .[0].entry.qualified and .[0].period.qualified and .[0].eos.emitted_at_end and
     .[1].literal_exact and (.[1].exact|not) and (.[1].entry.qualified|not) and
     .[1].first_wrong_copy_source.offset==$first_value and .[1].eos.emitted_at_end and
     .[2].literal_exact and (.[2].exact|not) and (.[2].period.qualified|not) and .[2].entry.qualified and
     .[2].first_wrong_copy_source.offset==$w.third_period and .[2].eos.emitted_at_end and
     (.[3].literal_exact|not) and (.[3].exact|not) and .[3].entry.qualified and .[3].period.qualified and
     (.[3].eos.emitted_at_end|not) and .[3].first_wrong_token.actual==null and
     .[3].first_wrong_token.offset==$w.third_period+1;
     "grader does not distinguish complete, same-token wrong-source and missing-EOS continuations") |
(try (verify_pass($w;$false_eos) | true) catch false) as $accepted |
need(($accepted|not);"claimed EOS without an emitted EOS passed") |
{synthetic:true,cases:.,false_eos_receipt_rejected:($accepted|not)}
