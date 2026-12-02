include "physical";
include "guard";
include "job-guard";
include "successor";
include "value";

def witness_lookup($w;$s;$operator):
  (if $s.lookup_cursor==null then null else $s.lookup_cursor+1 end) as $candidate |
  {index:$s.index,native_floor:0,native_ceiling:($w.prompt|length),effective_forms:[1223],
   candidate_address:$candidate,candidate_token:(if $candidate==null then null else $w.prompt[$candidate] end),
   native_ahead:(if $s.raw[15]==4294967295 then null else $s.raw[15] end),
   held_failed_read:true,held_winner:null,
   ladder_winner:(if $s.emitted==1 then {token:1,source:null,entry:$s.raw[16:21]} else null end),
   named_entry:$s.raw[16:21],
   incoming_cursor:$s.incoming_cursor,lookup_cursor:$s.lookup_cursor,action:$s.action,
   decision:($s|{index,incoming_cursor,lookup_cursor,release_pending,release_consumed:false}),
   active_before:$s.active_before,active_after:$s.active_after,release_armed:$s.release_armed,
   emitted:$s.emitted,source:$s.source,outgoing_cursor:$s.source,raw:$s.raw,proposal_raw:$s.proposal_raw,
   terminal:(if $s.emitted==1 then "eos" else null end),operator:$operator};

def exact_pass($w;$b;$stop;$at):
  endpoint($w;"job") as [$start,$period] |
  ($at+$period-$start+1) as $after |
  ($b.steps[$at] | .raw[0]=13 | .raw[2]=1223 | .raw[16:21]=[3,0,0,0,0] | .raw[21]=$start |
    .form=1223 | .source=$start | .attempt_source=$start | .active_after=$start | .action="job_value_entry") as $entry |
  ($stop.steps[-1] | .index=$after | .incoming_cursor=$period | .lookup_cursor=$period |
    .raw[14]=$period | .raw[15]=$w.prompt[$period+1] | .proposal_raw=.raw) as $eos |
  ($b.steps[:$at]+[$entry]+[$b.steps[4:$w.first_period+1][] | .index+=($at-3)]+[$eos]) as $steps |
  $b | .steps=$steps | .reply=[$steps[].emitted] | .terminal="eos" | .exhaustion=null |
  .discarded=false | .exhaustion_retry.retry=false | .mismatch_retry.retry=false |
  .job_value_entry_receipt={arm:"job",status:"selected",reason:null,index:$at,connector_index:($at-1),
    job_span:[$start,$period],home_span:endpoint($w;"home"),lookup_cursor:($start-1),incoming_cursor:null,
    selected_span:[$start,$period],source:$start,token:$entry.emitted,entry:[3,0,0,0,0],operator:"Entry::Next",
    lookups:[$steps[$at:$after+1][] | . as $s |
      witness_lookup($w;$s;if .index==$at then "Entry::Next"
        elif .index==$after then null else "CursorTrace::select" end)]};

def change_source($w;$p;$at;$source):
  ($p.steps[$at] | .source=$source | .attempt_source=$source | .raw[21]=$source) as $step |
  $p | .steps[$at]=$step |
  .job_value_entry_receipt.lookups[$at-.job_value_entry_receipt.index] |=
    witness_lookup($w;$step;.operator);

def assert_rejected($w;$ref;$attempt;$want):
  (try (verify_pass($w;$attempt) | verify_value($w;$ref;$attempt;"job") | "")
   catch .) as $error |
  need($error|startswith($want);"synthetic rejection missing or wrong: "+$want+" got "+$error);

($refs[0].rows[]|select(.pending=="job")) as $w |
($refs[0].rows[]|select(.pending=="stop")) as $stop |
($raw[0].rows|INDEX(.id)) as $x |
($old[0].rows|INDEX(.id)) as $opener |
($next[0].rows|INDEX(.id)) as $rival |
successor_reference($w;$opener[$w.id];$rival[$w.id]) as $ref |
($x[$w.id].passes[0]) as $b |
value_slot($w) as $at |
exact_pass($w;$b;$x[$stop.id].passes[0];$at) as $good |
verify_pass($w;$good) |
verify_gate($w;$good;"job";$donor[0].stop.suffix) |
verify_job($w;$opener[$w.id];$good;"authenticated") |
verify_successor($w;$ref;$good;"authenticated") |
verify_value($w;$ref;$good;"job") |
change_source($w;$good;$at;$w.sources.home.start) as $wrong_head |
(change_source($w;$good;$at+1;(($w.prompt|length)+4))) as $wrong_second |
(change_source($w;$good;$w.third_period;$w.sources.home.period)) as $wrong_period |
($good | .steps[$at+1].release_armed=true | .job_value_entry_receipt.lookups[1].release_armed=true) as $fake_release |
($good | .job_value_entry_receipt.lookups[-1].decision.release_pending=false) as $fake_post |
($good | .job_value_entry_receipt.lookups[-1].operator="Entry::Next") as $fake_operator |
($good | .steps|=.[0:-1] | .reply|=.[0:-1] | .terminal="cap" |
         .job_value_entry_receipt.lookups|=.[0:-1]) as $cap |
($cap | .terminal="eos") as $label |
assert_rejected($w;$ref;$wrong_head;"typed entry did not select the registered physical address") |
assert_rejected($w;$ref;$wrong_second;"missing bounded progress or falsely armed selected-period release") |
assert_rejected($w;$ref;$wrong_period;"missing bounded progress or falsely armed selected-period release") |
assert_rejected($w;$ref;$fake_release;"missing bounded progress or falsely armed selected-period release") |
assert_rejected($w;$ref;$fake_post;"value lookup does not agree") |
assert_rejected($w;$ref;$fake_operator;"missing bounded progress or falsely armed selected-period release") |
assert_rejected($w;$ref;$label;"incoherent emission or false EOS") |
verify_value($w;$ref;$cap;"job") |
[["complete",$good],["same_ID_wrong_entry",$wrong_head],["same_ID_wrong_second",$wrong_second],
 ["same_ID_wrong_period",$wrong_period],["cap_at_period",$cap]] |
map(. as [$case,$pass] | value_score($w;$opener[$w.id];$ref;$pass) |
    {case:$case,literal_exact,original_address_exact,first_wrong_token,first_wrong_source,
     second:.value.second,period:.value.period,post_period:(.value.post_period|{actual,terminal,native})}) |
need(.[0].literal_exact and .[0].original_address_exact and .[0].period.released and
     .[0].post_period.native and .[0].post_period.actual.id==1 and
     all(.[1:4][]; .literal_exact and (.original_address_exact|not) and .first_wrong_token==null) and
     .[1].first_wrong_source.offset==$at and .[2].first_wrong_source.offset==$at+1 and
     .[3].first_wrong_source.offset==$w.third_period and
     (.[4].literal_exact|not) and (.[4].original_address_exact|not) and
     .[4].first_wrong_token.offset==$w.third_period+1 and .[4].first_wrong_token.actual==null and
     .[4].period.released and .[4].post_period.terminal=="cap" and (.[4].post_period.native|not);
     "complete, wrong-address or capped reply scored incorrectly") |
{synthetic:true,cases:.,rejected:["same-ID wrong entry","same-ID wrong second","same-ID wrong period",
 "early armed release","forged post-period decision","substituted native operator","EOS label without emission"]}
