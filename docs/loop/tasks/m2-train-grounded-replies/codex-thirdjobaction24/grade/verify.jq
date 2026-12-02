include "physical";
include "guard";
include "job-guard";
include "successor";
include "value";
include "observations";

def third_offset($w): $w.third_period+1;
def third_read($p): $p.third_job_action_receipt;

def expected_choice($state):
  if $state=="stop" then {form:1223,token:1,entry:[1,0,0,0,1],action:"native_eos"}
  elif $state=="home" then {form:1553,token:617,entry:[1,0,0,0,617],action:"released"}
  else null end;

def final_step_ok($p):
  true_eos($p) and
  ($p.steps[-1] as $s |
   (if $s.index==(third_read($p).index) and third_read($p).arm=="stop" and $s.raw[0]<=1 then
      third_read($p).arm=="stop" and $s.raw[2]==1223 and $s.raw[16:21]==[1,0,0,0,1]
    else ordinary_emission($s) end));

def check_attempts($w;$r):
  need(($r.passes|type)=="array" and ($r.passes|length)<=2 and
       (if ($r.passes|length)==0 then $r.reply==[] and $r.terminal=="abstained"
        else $r.reply==$r.passes[-1].reply and $r.terminal==$r.passes[-1].terminal and
             $r.passes[-1].discarded==false and all($r.passes[:-1][];.discarded==true) end);
       "invalid attempt/retention schema "+$w.id) |
  reduce $r.passes[] as $p (.;
    need(($p.reply|type)=="array" and ($p.steps|type)=="array" and
         ($p.terminal=="eos" or $p.terminal=="cap" or $p.terminal=="exhausted") and
         ($p.reply|length)==($p.steps|length) and
         all($p.steps|to_entries[]; verify_step($w;$p;.key;.value)) and
         (if $p.terminal=="eos" then final_step_ok($p) else ($p.reply|n(.==1))==0 end);
         "incoherent raw emission, source, or true EOS "+$w.id)) |
  verify_retry($w;$r);

def cap_at_release($p;$at):
  $p | .steps=.steps[:$at] | .reply=.reply[:$at] | .terminal="cap" | .exhaustion=null |
  .job_value_entry_receipt.lookups |= map(select(.index<$at));

def ordinary_read($receipt): $receipt.ordinary.held_winner//$receipt.ordinary.ladder_winner;

def verify_ordinary($w;$p;$at;$ordinary):
  need($ordinary.index==$at and
       $ordinary.incoming_cursor==$w.sources.job.period and $ordinary.lookup_cursor==$w.sources.job.period and
       $ordinary.native_ceiling==($w.prompt|length) and ($ordinary.native_floor|id_ok) and
       $ordinary.native_floor<=$ordinary.native_ceiling and
       $ordinary.candidate_address==($w.sources.job.period+1) and
       $ordinary.candidate_token==address_token($w;$p;$at;$ordinary.candidate_address) and
       all([$ordinary.held_winner,$ordinary.ladder_winner][] | select(.!=null);
           if .source==null then true else address_token($w;$p;$at;.source)==.token end);
       "ordinary lookup crossed the original period, lost provenance or disagreed with proposal "+$w.id);

def verify_next($w;$p;$at;$lookup):
  $p.steps[$at] as $s |
  if $s==null and $p.exhaustion.index!=$at then
    need($lookup==null;"post-decision lookup fabricated past cap or EOS "+$w.id)
  else
    need($lookup.index==$at and
         (if $s==null then $lookup.terminal=="exhausted" and $lookup.raw==null
          else $lookup.raw==$s.raw and $lookup.proposal_raw==$s.proposal_raw and
               $lookup.emitted==$s.emitted and $lookup.source==$s.source and
               $lookup.incoming_cursor==$s.incoming_cursor and $lookup.lookup_cursor==$s.lookup_cursor and
               $lookup.terminal==(if $s.emitted==1 then "eos" else null end) end);
         "next-step receipt does not describe the subsequent ordinary writer decision "+$w.id)
  end;

def verify_choices($w;$read;$want;$s):
  $read.selected_lookup as $focus |
  need(($focus|type)=="object" and $focus.index==$read.index and $focus.forms==[$want.form] and
       $focus.state==(if $read.arm=="stop" then "nothing" else "home" end) and
       ($read.placements|length)==2 and
       ($read.placements|map({form,entry}))==[{form:1223,entry:[1,0,0,0,1]},{form:1553,entry:[1,0,0,0,617]}] and
       ($read.placements|map([.history,.tail,.empty,.right,.wrong])|unique|length)==1 and
       all($read.placements[]; .status=="stored" or .status=="installed" or .status=="shadowed") and
       (if $focus.winner!=null then
          $focus.winner.form==$want.form and $focus.winner.token==$want.token and
          $focus.winner.entry==$want.entry and $focus.winner.source==null and
          $read.selected.form==$want.form and $read.selected.token==$want.token and
          $read.selected.entry==$want.entry and $read.selected.source==null and
          $read.selected_row_origin==
            (if any($read.placements[];.form==$want.form and .status=="stored") then "stored" else "diagnostic-overlay" end) and
          $s.raw[0]<=1 and $s.raw[2]==$want.form and $s.raw[16:21]==$want.entry and
          $s.raw[21]==4294967295 and $s.emitted==$want.token and $s.source==null and
          $s.action==$want.action and $s.active_before==null and $s.active_after==null and
          $s.release_pending==true and ($s.release_armed|not)
        else $read.selected_row_origin==null and ($s==null or ordinary_emission($s)) end);
       "supplied state lacks the matched typed candidates or a genuine focused read "+$w.id+" "+$read.arm);

def verify_third($w;$ref;$p;$arm):
  third_offset($w) as $at |
  $p.steps[$at] as $s |
  third_read($p) as $read |
  (released_at($w;$p;value_slot($w);endpoint($w;"job"))) as $released |
  ($released and ($s!=null or $p.exhaustion.index==$at)) as $offered |
  if $arm=="predecessor" or ($offered|not) then
    need($read==null;"third-action receipt outside an actual verified post-period lookup "+$w.id) |
    verify_value($w;$ref;$p;"job")
  else
    verify_value($w;$ref;cap_at_release($p;$at);"job") |
    need(($read|type)=="object" and $read.arm==$arm and $read.index==$at and
         $read.entry_index==value_slot($w) and $read.period_index==$at-1 and
         $read.period_source==$w.sources.job.period and $read.job_span==endpoint($w;"job") and
         $read.decision.index==$at and $read.decision.incoming_cursor==$w.sources.job.period and
         $read.decision.lookup_cursor==$w.sources.job.period and $read.decision.release_pending==true and
         $read.emitted==$s.emitted and $read.source==$s.source and $read.raw==$s.raw and $read.action==$s.action and
         $read.next_step==$p.steps[$at+1] and $read.pass_terminal==$p.terminal and
         $read.terminal==(if $s==null then "exhausted" elif $s.emitted==1 then "eos" else null end);
         "third-action receipt does not match the verified original-period transition "+$w.id+" "+$arm) |
    verify_ordinary($w;$p;$at;$read.ordinary) |
    verify_next($w;$p;$at+1;$read.next_lookup) |
    (first($p.job_value_entry_receipt.lookups[] | select(.index==$at)) // null) as $post |
    need(($p.job_value_entry_receipt.lookups[-1].index)==$at and $post.emitted==$s.emitted and
         $post.source==$s.source and $post.raw==$s.raw and
         $post.incoming_cursor==$w.sources.job.period and $post.operator==null;
         "existing value receipt type or release decision changed "+$w.id+" "+$arm) |
    if $arm=="native" then
      need($read.selected_lookup==null and $read.placements==[] and ($s==null or ordinary_emission($s));
           "native third decision applied focus "+$w.id)
    else
      expected_choice($arm) as $want |
      verify_choices($w;$read;$want;$s)
    end
  end;

def drop_third_row: del(.passes[].third_job_action_receipt);

def compare_attempts($w;$base;$test;$arm):
  third_offset($w) as $at |
  need(($base|del(.passes,.reply,.terminal))==($test|del(.passes,.reply,.terminal));
       "role, physical spans, or reader fields changed "+$w.id+" "+$arm) |
  (if $arm=="native" then
    need(($test|drop_third_row)==$base;"new native trace drifted from #4245 "+$w.id)
   else . end) |
    ([$base.passes,$test.passes]|map(length)|min) as $matched |
    reduce range($matched) as $attempt (.;
      $base.passes[$attempt] as $a | $test.passes[$attempt] as $b |
      if third_read($b)==null then
        need(($b|del(.third_job_action_receipt))==$a;"unreached/capped release changed "+$w.id+" "+$arm)
      else
        ordinary_read(third_read($b)) as $ordinary |
        $a.steps[$at] as $previous |
        need($a.steps[:$at]==$b.steps[:$at] and
             ($a|{job_opener_receipt,job_successor_receipt,post_home_receipt,release_receipts,retry_policy})==
             ($b|{job_opener_receipt,job_successor_receipt,post_home_receipt,release_receipts,retry_policy}) and
             ($a.job_value_entry_receipt|.lookups|map(select(.index<$at)))==
             ($b.job_value_entry_receipt|.lookups|map(select(.index<$at))) and
             (if $previous!=null then
                $ordinary.token==$previous.stock_token and $ordinary.source==$previous.stock_source and
                $ordinary.entry==$previous.proposal_raw[16:21] and
                (if $previous.proposal_raw[0]<=1 then $ordinary.form==$previous.proposal_raw[2] else true end)
              else $a.exhaustion.index==$at and $ordinary==null end);
             "changed raw prefix, pre-release operators or shadow proposal "+$w.id+" "+$arm)
      end) |
    need(($base.passes|length)==($test.passes|length) or
         ($matched==1 and third_read($test.passes[0])!=null and
          ($base.passes[0]|retrying)!=($test.passes[0]|retrying));
         "retry count changed independently of third action or inherited fallback "+$w.id+" "+$arm);
