# Compare the same numbered attempt from separate invocations of one prompt.
include "physical";
def without_gate: del(.post_home_receipt);
def untouched: .passes |= map(without_gate);
def verify_first($w;$p):
  ($w.first_period+1) as $at |
  $p.release_receipts[0] as $t | $p.steps[$at] as $s |
  $t.index==$at and $t.period_index==$w.first_period and $t.period_source==$w.sources.job.period and
  $t.pending=="home" and $t.first_role=="job" and $t.lookup=="live" and $t.status=="selected" and
  $t.next_span==endpoint($w;"home") and $t.desired_token==617 and $s.emitted==617 and
  $t.selected_source==$s.source and $s.incoming_cursor==$w.sources.job.period and
  $s.lookup_cursor==$w.sources.job.period and $s.release_pending==true and
  (if $t.selected_layer=="held" then
    $s.raw[0]<=1 and $s.raw[2]==$t.selected_key.form and $s.raw[5]==$t.selected_key.tail and
    $s.raw[6:14]==$t.selected_key.history and $s.raw[16:21]==$t.selected_entry
   else $t.selected_layer=="ladder" and $s.raw[0]==2 end);
def verified_home($w;$p):
  verify_first($w;$p) and
  all(range(0;$w.home_period+1);exact_step($w;$p;.)) and
  all([range(3;$w.first_period+1),range($w.first_period+4;$w.home_period+1)][];
    . as $i | $p.steps[$i] as $s |
    $s.attempt_source==$w.copy[$i] and
    $s.action==(if $i==3 or $i==$w.first_period+4 then "entry_latch" else "continue" end) and
    $s.release_armed==($i==$w.first_period or $i==$w.home_period));

def authentic_eos_row:
  .token==1 and .copy_token==null and .output_order==2 and
  (.winner=="row" or .winner=="row_agreement") and
  any(.rows[]; .key==393486451 and .order==2 and .present==true and .output==1 and
      any(.slots[];.==[0,1,9]) and .trust==[0,8]);

def verify_gate($w;$p;$offer;$donor):
  ($w.home_period+1) as $at |
  $p.post_home_receipt as $t |
  need(($p.release_receipts|type)=="array" and ($p.release_receipts|length)<=1 and
       (($t==null) or ($t|type)=="object");
       "duplicate or malformed release receipt "+$w.id) |
  if $t==null then
    need(verified_home($w;$p)|not;"missing authenticated home decision "+$w.id)
  else
    need(verified_home($w;$p) and
         $t.index==$at and $t.period_index==$at-1 and $t.period_source==$w.sources.home.period and
         $t.job_span==endpoint($w;"job") and $t.home_span==endpoint($w;"home") and
         $t.first_release_index==$w.first_period+1 and
         $t.incoming_cursor==$w.sources.home.period and $t.lookup_cursor==$w.sources.home.period and
         $t.pending==$offer and
         ($t.live_history|length)==8 and all($t.live_history[];id_ok) and
         ($t.live_tail|id_ok) and ($t.live_forms|type)=="array" and all($t.live_forms[];id_ok) and
         ($t.live_empty|type)=="boolean" and
         ($t.live_window|length)>0 and
         ($w.prompt+$p.reply[:$at]|.[-($t.live_window|length):])==$t.live_window and
         (if $p.steps[$at]==null then $p.terminal=="exhausted" and ($p.steps|length)==$at
          else $p.steps[$at].release_pending==true and $p.steps[$at].incoming_cursor==$t.incoming_cursor and
               $p.steps[$at].lookup_cursor==$t.lookup_cursor
          end);
         "early, crossed, or wrong-direction release receipt "+$w.id) |
    if $offer=="stop" then
      need($t.donor_suffix==$donor and $t.donor_pair_key==393486451 and $t.ladder_read.window==$donor and
           ($t.status=="selected" or $t.status=="row_unavailable");
           "wrong archived EOS query or status "+$w.id) |
      if $t.status=="selected" then
        need(($t.ladder_read|authentic_eos_row) and $t.selected_layer=="ladder" and
             $t.selected_slot==0 and $t.selected_count==9 and $t.ladder_origin==$t.ladder_read.winner and
             $p.steps[$at].action=="native_eos" and $p.steps[$at].emitted==1 and
             $p.steps[$at].stock_token==1 and $p.steps[$at].stock_source==null and
             $p.steps[$at].raw[0]==2 and $p.steps[$at].proposal_raw[0]==2 and
             $p.steps[$at].source==null and $p.terminal=="eos" and ($p.steps|length)==($at+1);
             "receipt lacks the authenticated D11 EOS emission "+$w.id)
      else
        need(($t.ladder_read|authentic_eos_row|not) and
             $t.selected_layer==null and $t.selected_slot==null and $t.selected_count==null and $t.ladder_origin==null;
             "available EOS claimed unavailable "+$w.id)
      end
    else
      need($t.status=="native" and $t.donor_suffix==null and $t.donor_pair_key==null and
           $t.ladder_read==null and $t.selected_layer==null and $t.selected_count==null and $t.selected_slot==null;
           "unoffered EOS query "+$w.id)
    end
  end;

def live_input: {index,period_index,period_source,first_release_index,incoming_cursor,lookup_cursor,
                 job_span,home_span,live_forms,live_history,live_tail,live_empty,live_window};
def compare_arm($w;$native;$other;$offer;$donor):
  ($w.home_period+1) as $stop |
  need(($native|del(.passes,.reply,.terminal))==($other|del(.passes,.reply,.terminal));
       "changed role/source/reader forms "+$w.id) |
  reduce $other.passes[] as $p (.; verify_gate($w;$p;$offer;$donor)) |
  ($native.passes|length) as $np | ($other.passes|length) as $op |
  ([$np,$op]|min) as $matching |
  reduce range(0;$matching) as $i (.;
    $native.passes[$i] as $a | $other.passes[$i] as $b |
    need($a.steps[:$stop]==$b.steps[:$stop] and
         $a.release_receipts==$b.release_receipts and $a.retry_policy==$b.retry_policy and
         ($a.post_home_receipt|if .==null then null else live_input end)==
         ($b.post_home_receipt|if .==null then null else live_input end);
         "changed words, cursor or first release before home "+$w.id+" attempt "+($i|tostring)) |
    if $b.post_home_receipt.status=="selected" then . else
      need(($a|without_gate|del(.discarded))==($b|without_gate|del(.discarded));
           "a pass-through attempt changed outside the allowed decision "+$w.id+" attempt "+($i|tostring))
    end
  ) |
  need($np==$op or ($matching==1 and $other.passes[0].post_home_receipt.status=="selected" and
      $native.passes[0].discarded!=$other.passes[0].discarded and
      (($native.passes[0].mismatch_retry.retry//false)!=($other.passes[0].mismatch_retry.retry//false) or
       ($native.passes[0].exhaustion_retry.retry//false)!=($other.passes[0].exhaustion_retry.retry//false)));
      "retry cardinality changed without a selected first-pass release and matching retry receipt "+$w.id);

def guard_report($native;$other):
  {matched_attempt_prefixes:([$native.passes|length,$other.passes|length]|min),
   unmatched_native_retry:((($native.passes|length)>($other.passes|length))),
   unmatched_arm_retry:((($native.passes|length)<($other.passes|length))),
   native_first_retry:$native.passes[0].mismatch_retry,
   arm_first_retry:$other.passes[0].mismatch_retry,
   native_exhaustion_retry:$native.passes[0].exhaustion_retry,
   arm_exhaustion_retry:$other.passes[0].exhaustion_retry};
