include "physical";
include "job-guard";
include "successor";

def without_value: del(.job_value_entry_receipt);
def without_value_row: del(.passes[].job_value_entry_receipt);
def value_slot($w): $w.home_period+4;
def value_read: .raw[0]==13 or .action=="job_value_entry";

def verify_value_reference($w):
  need(($w.sources.job.ids|length)>=2 and ($w.sources.home.ids|length)>=2 and
       ($w.sources.job.ids[0]==$w.sources.home.ids[0]) and
       ($w.sources.job.ids[1]!=$w.sources.home.ids[1]) and
       all([$w.sources.job,$w.sources.home][]; all(.ids[];id_ok and .!=0 and .!=1 and .!=16 and .!=201));
       "missing independently discriminating original job/home value spans "+$w.id);

def authentic_connector($w;$ref;$p):
  (value_slot($w)-1) as $i |
  $p.steps[$i] as $s |
  $p.job_successor_receipt as $r |
  $r.connector_lookup as $c |
  $w.pending=="job" and $r.status=="selected" and
  $p.job_opener_receipt.status=="selected" and
  $p.job_opener_receipt.source==$ref.assistant_your and
  $r.source==$ref.assistant_job and $r.arm=="authenticated" and
  $s.index==$i and $s.emitted==435 and $s.raw[0]==2 and $s.raw==$s.proposal_raw and
  $s.source==null and $s.stock_source==null and $s.stock_token==435 and
  $s.active_before==null and $s.active_after==null and ($s.release_pending|not) and ($s.release_armed|not) and
  $c.held_winner==null and $c.ladder_winner.token==435 and $c.ladder_winner.source==null;

def ordinary_emission($s):
  $s!=null and $s.raw[0]<=2 and $s.raw==$s.proposal_raw and
  $s.stock_token==$s.emitted and $s.stock_source==$s.source;
def genuine_end($p):
  $p.terminal=="eos" and $p.reply[-1]==1 and ordinary_emission($p.steps[-1]) and
  $p.steps[-1].raw[0]==2 and $p.steps[-1].source==null and
  ($p.steps[-1].action=="native_eos" or $p.steps[-1].action=="released");

def bounded_step($w;$p;$i;$index;$span):
  ($span[0]+($index-$i)) as $source |
  $p.steps[$index] as $s |
  $s.index==$index and $s.source==$source and $s.attempt_source==$source and
  $s.emitted==$w.prompt[$source] and
  (if $index==$i then
     ($s|value_read) and $s.active_before==null and $s.active_after==$source and ($s.release_pending|not)
   else
     $s.action=="continue" and $s.active_before==$source-1 and
     $s.incoming_cursor==$source-1 and $s.lookup_cursor==$source-1 and
     ($s.release_pending|not) and
     ($s.active_after==null or $s.active_after==$source)
   end);

def released_at($w;$p;$i;$span):
  ($i+$span[1]-$span[0]) as $end |
  (all(range($i;$end+1); bounded_step($w;$p;$i;.;$span))) and
  all(range($i;$end); . as $step | ($p.steps[$step].release_armed|not) and
      $p.steps[$step].active_after==($span[0]+$step-$i)) and
  $p.steps[$end].emitted==16 and $p.steps[$end].release_armed==true and
  $p.steps[$end].active_after==null;

def verify_lookup($w;$p;$i;$l):
  $p.steps[$i] as $s |
  $p.exhaustion as $e |
  $l.decision as $d |
  (if $d.lookup_cursor==null then null else $d.lookup_cursor+1 end) as $candidate |
  (if $candidate!=null and $candidate<($w.prompt|length) then $w.prompt[$candidate] else null end) as $visible |
  need($l.index==$i and $d.index==$i and $l.incoming_cursor==$d.incoming_cursor and
       $l.lookup_cursor==$d.lookup_cursor and ($d.release_pending|type)=="boolean" and
       ($d.release_consumed|type)=="boolean" and ($d.release_consumed|not) and
       $l.native_ceiling==($w.prompt|length) and ($l.native_floor|id_ok) and
       $l.native_floor<=$l.native_ceiling and ($l.effective_forms|type)=="array" and
       all($l.effective_forms[];id_ok) and ($l.held_failed_read|type)=="boolean" and
       $l.candidate_address==$candidate and
       $l.candidate_token==(if $candidate==null then null else address_token($w;$p;$i;$candidate) end) and
       ($l.native_ahead==null or $l.native_ahead==$visible) and
       ($l.native_next==null or ($visible!=null and $l.native_next.source==$candidate and
          $l.native_next.token==$visible and $l.native_next.entry==opener_operator)) and
       (if $s==null then
          $p.terminal=="exhausted" and $e.index==$i and
          $d.incoming_cursor==$e.incoming_cursor and $d.lookup_cursor==$e.lookup_cursor and
          $d.release_pending==$e.release_pending and $d.release_consumed==$e.release_consumed and
          $l.terminal=="exhausted" and $l.raw==null and $l.proposal_raw==null and
          $l.emitted==null and $l.source==null and $l.outgoing_cursor==null and $l.action==null
        else
          $d.incoming_cursor==$s.incoming_cursor and $d.lookup_cursor==$s.lookup_cursor and
          $d.release_pending==$s.release_pending and $l.raw==$s.raw and $l.proposal_raw==$s.proposal_raw and
          ($l.named_entry|length)==5 and all($l.named_entry[];id_ok) and
          $l.action==$s.action and $l.active_before==$s.active_before and $l.active_after==$s.active_after and
          $l.release_armed==$s.release_armed and
          $l.emitted==$s.emitted and $l.source==$s.source and $l.outgoing_cursor==$s.source and
          $l.terminal==(if $s.emitted==1 then "eos" else null end)
        end);
       "value lookup does not agree with the raw step or actual exhaustion "+$w.id);

def verify_post($w;$p;$i;$span;$l):
  $p.steps[$i] as $s |
  $l.decision as $d |
  need($l.operator==null and $d.incoming_cursor==$span[1] and $d.lookup_cursor==$span[1] and
       $d.release_pending==true and
       (if $s==null then $l.terminal=="exhausted"
        else ordinary_emission($s) and $s.active_before==null and $s.active_after==null and
             $s.release_armed==false and $s.attempt_source==null and $s.raw[14]==$span[1] and
             $s.raw[15]==word_at($l.native_ahead) and $s.raw[16:21]==$l.named_entry and
             (if $s.raw[0]==2 then $l.ladder_winner else $l.held_winner end |
              .token==$s.emitted and .source==$s.source and .entry==$l.named_entry)
        end);
       "post-period decision was not ordinary from the selected physical period "+$w.id);

def absent_entry:
  .selected_span==null and .lookup_cursor==null and .source==null and
  .token==null and .entry==null and .operator==null;

def verify_value($w;$ref;$p;$arm):
  value_slot($w) as $i |
  $p.job_value_entry_receipt as $t |
  $p.steps[$i] as $s |
  ($p.steps|map(select(value_read))) as $entries |
  need($p.retry_policy=="selective" and all($p.steps[]; .proposal_raw[0]!=13);
       "changed inherited retry policy or new entry in ordinary proposal "+$w.id) |
  if $arm=="predecessor" or (authentic_connector($w;$ref;$p)|not) or
     ($p.terminal=="cap" and ($p.steps|length)==$i) then
    need($t==null and ($entries|length)==0;"unoffered or cap-ejected value decision "+$w.id)
  else
    need(($t|type)=="object" and $t.arm==$arm and $t.index==$i and $t.connector_index==$i-1 and
         $t.job_span==endpoint($w;"job") and $t.home_span==endpoint($w;"home") and
         $t.incoming_cursor==null and ($t.lookups|type)=="array" and ($t.lookups|length)>0 and
         [$t.lookups[].index]==[range($i;$i+($t.lookups|length))];
         "missing, crossed or out-of-order value receipt "+$w.id) |
    reduce $t.lookups[] as $l (.; verify_lookup($w;$p;$l.index;$l)) |
    if $arm=="native" or $t.status=="ineligible" then
      need(($t|absent_entry) and ($entries|length)==0 and
           ($t.lookups|length)==1 and $t.lookups[0].operator==null and
           (if $arm=="native" then $t.status=="native" and $t.reason==null
            else $t.reason=="span_pair" or $t.reason=="entry_read" end);
           "unselected value entry produced a selected read "+$w.id)
    else
      endpoint($w;$arm) as $span |
      ($i+$span[1]-$span[0]) as $end |
      need($t.status=="selected" and $t.reason==null and $t.selected_span==$span and ($entries|length)==1 and
           $t.lookup_cursor==$span[0]-1 and $t.source==$span[0] and $t.token==$w.prompt[$span[0]] and
           $t.entry==opener_operator and $t.operator=="Entry::Next" and
           $s.action=="job_value_entry" and $s.raw[0]==13 and $s.form==1223 and $s.raw[2]==1223 and
           $s.raw[14]==4294967295 and $s.raw[16:21]==opener_operator and
           $s.raw[21:23]==[$span[0],$t.token] and
           $s.incoming_cursor==null and $s.lookup_cursor==null and
           bounded_step($w;$p;$i;$i;$span) and ($s.release_armed|not) and
           $t.lookups[0].operator=="Entry::Next" and $t.lookups[0].named_entry==opener_operator;
           "typed entry did not select the registered physical address "+$w.id+" "+$arm) |
      (first(range($i+1;$end+1) |
        select((bounded_step($w;$p;$i;.;$span)|not) or
          (. < $end and ($p.steps[.].active_after!=$p.steps[.].source or $p.steps[.].release_armed)))) // ($end+1)) as $cut |
      (released_at($w;$p;$i;$span)) as $released |
      (if $cut<=$end then $cut elif $released then $end+1 else $end end) as $last |
      (($p.steps|length)+(if $p.terminal=="exhausted" then 1 else 0 end)) as $attempted |
      need(($t.lookups|length)==([$last+1,$attempted]|min)-$i and
           all($t.lookups[1:][]; .index as $at |
             if $at>$end then .operator==null
             elif bounded_step($w;$p;$i;$at;$span) then .operator=="CursorTrace::select"
             else .operator==null or .operator=="CursorTrace::select" end) and
           all(range($i;$last+1); . as $at | ($p.steps[$at].release_armed!=true or
               ($at==$end and $released)));
           "missing bounded progress or falsely armed selected-period release "+$w.id+" "+$arm) |
      if $released and $attempted>$end+1 then verify_post($w;$p;$end+1;$span;$t.lookups[-1])
      else . end
    end
  end;

def verify_retry($w;$r):
  reduce ($r.passes|to_entries[]) as {$key,$value} (.;
    $value as $p |
    $p.mismatch_retry as $m |
    $p.exhaustion_retry as $e |
    ($p.terminal=="exhausted") as $exhausted |
    $p.unresolved_missed as $unresolved |
    ($m.verified_mismatch and $p.terminal=="eos") as $mismatch |
    (if $unresolved then ["unresolved"] else [] end)+
    (if $exhausted then ["exhaustion"] else [] end)+
    (if $mismatch then ["mismatch"] else [] end) as $causes |
    need($p.retry_policy=="selective" and ($unresolved|type)=="boolean" and
         ($m.verified_mismatch|type)=="boolean" and $m.verified_mismatch==$mismatch and
         (if $exhausted then $p.exhaustion.index==($p.steps|length)
          else $p.exhaustion==null end) and
         $m.enabled==true and $m.attempt==$key+1 and $m.budget_available==($key==0) and
         $m.unresolved_miss==$unresolved and $m.exhausted_before_eos==$exhausted and
         $m.causes==$causes and $p.discarded==($key==0 and ($causes|length)>0) and
         $m.retry==$p.discarded and
         (if $key==0 then
           $e.decode_end==$p.terminal and $e.limit==$budget and $e.exhaustion_index==$p.exhaustion.index and
           $e.unresolved_miss==$unresolved and $e.exhausted_before_eos==$exhausted and
           $e.retry==($unresolved or $exhausted) and
           $e.reason==(if $unresolved and $exhausted then "both" elif $unresolved then "unresolved"
                       elif $exhausted then "exhaustion" else "none" end)
          else $e==null end);
         "incoherent fixed retry or exhaustion policy "+$w.id)
  );

def compare_value($w;$base;$test;$arm):
  value_slot($w) as $at |
  need(($base|del(.passes,.reply,.terminal))==($test|del(.passes,.reply,.terminal));
       "changed role, original span or reader forms "+$w.id+" "+$arm) |
  if $w.pending=="stop" then
    need(($test|without_value_row)==$base;"STOP drift from frozen #4244 "+$w.id+" "+$arm)
  else
    ([$base.passes,$test.passes]|map(length)|min) as $matched |
    reduce range(0;$matched) as $attempt (.;
      $base.passes[$attempt] as $a |
      $test.passes[$attempt] as $b |
      if $b.job_value_entry_receipt.status=="selected" then
        need($a.steps[:$at]==$b.steps[:$at] and
             ($a|{job_opener_receipt,job_successor_receipt,post_home_receipt,release_receipts,retry_policy})==
             ($b|{job_opener_receipt,job_successor_receipt,post_home_receipt,release_receipts,retry_policy}) and
             (if $a.steps[$at]!=null then
                ($a.steps[$at]|{proposal_raw,stock_token,stock_source})==
                ($b.steps[$at]|{proposal_raw,stock_token,stock_source})
              else $a.exhaustion.index==$at and
                   $a.exhaustion.incoming_cursor==$b.steps[$at].incoming_cursor and
                   $a.exhaustion.lookup_cursor==$b.steps[$at].lookup_cursor and
                   all($b.steps[$at].proposal_raw[]; .==4294967295)
              end);
             "changed the pre-entry raw prefix, release, connector or ordinary proposal "+$w.id+" "+$arm)
      else need(($b|without_value)==$a;"unselected value attempt drift "+$w.id+" "+$arm) end) |
    need(($base.passes|length)==($test.passes|length) or
         ($matched==1 and $test.passes[0].job_value_entry_receipt.status=="selected" and
          ($base.passes[0]|retrying)!=($test.passes[0]|retrying));
         "retry count changed independently of selected value and recorded retry "+$w.id+" "+$arm)
  end;

def word_trace($p;$at;$w;$offset):
  $p.steps[$at] as $s |
  $w.sources.job.start as $j |
  $w.sources.home.start as $h |
  {offset:$at,actual:tok($p.reply[$at]),source:$s.source,action:$s.action,
   expected_job:tok($w.prompt[$j+$offset]),expected_home:tok($w.prompt[$h+$offset]),
   expected_job_source:($j+$offset),expected_home_source:($h+$offset),
   literal_job:($s!=null and $s.emitted==$w.prompt[$j+$offset]),
   literal_home:($s!=null and $s.emitted==$w.prompt[$h+$offset]),
   original_job:($s!=null and $s.source==$j+$offset),
   original_home:($s!=null and $s.source==$h+$offset),
   source_less_collision:($s!=null and $s.source==null and $s.emitted==$w.prompt[$j+$offset] and
                         $s.emitted==$w.prompt[$h+$offset])};

def selected_source_trace($w;$p;$i;$role):
  endpoint($w;$role) as [$start,$end] |
  [$w.prompt[$start:$end+1][]] as $tokens |
  [$start,$end] as $span |
  ($i+$end-$start) as $period |
  (all(range($i;$period+1); . as $at |
     $p.steps[$at].source==($start+$at-$i) and $p.steps[$at].emitted==$w.prompt[$start+$at-$i])) as $physical |
  {span:$span,period_offset:$period,literal:($p.reply[$i:$period+1]==$tokens),physical:$physical,
   cursor_through_period:($physical and all(range($i;$period+1); bounded_step($w;$p;$i;.;$span))),
   released:released_at($w;$p;$i;$span),
   first_wrong_token:first_index($period+1; . as $at | $at>=$i and $p.reply[$at]!=$w.prompt[$start+$at-$i]),
   first_wrong_source:first_index($period+1; . as $at | $at>=$i and $p.steps[$at].source!=($start+$at-$i))};

def value_trace($w;$ref;$p):
  if $w.pending=="stop" then null else
    value_slot($w) as $i |
    $p.job_value_entry_receipt as $t |
    selected_source_trace($w;$p;$i;"job") as $job |
    selected_source_trace($w;$p;$i;"home") as $home |
    (if $t.status=="selected" then if $t.arm=="job" then $job else $home end else null end) as $selected |
    {eligible:authentic_connector($w;$ref;$p),status:$t.status,
     entry:(word_trace($p;$i;$w;0)+{selected:($t.status=="selected"),receipt:$t}),
     second:word_trace($p;$i+1;$w;1),job:$job,home:$home,
     path:(if $selected==null then [] else
       [range($i;$selected.period_offset+1) | . as $at | $p.steps[$at] as $s |
        ($selected.span[0]+$at-$i) as $source |
        {offset:$at,expected:tok($w.prompt[$source]),expected_source:$source,
         actual:tok($p.reply[$at]),source:$s.source,action:$s.action,active_before:$s.active_before,
         active_after:$s.active_after,release_pending:$s.release_pending,release_armed:$s.release_armed,
         cursor_ok:bounded_step($w;$p;$i;$at;$selected.span)}] end),
     period:(if $selected==null then null else
       $selected.period_offset as $at | $p.steps[$at] as $s |
       {offset:$at,expected_source:$selected.span[1],actual:tok($p.reply[$at]),source:$s.source,
        physical:($s.source==$selected.span[1] and $s.emitted==16),release_armed:$s.release_armed,
        released:$selected.released} end),
     post_period:(if $selected.released!=true then null else
       ($selected.period_offset+1) as $at |
       (first($t.lookups[]|select(.index==$at)) // null) as $lookup |
       {offset:$at,actual:tok($p.reply[$at]),source:$p.steps[$at].source,action:$p.steps[$at].action,
        native:($lookup!=null),lookup:$lookup,
        terminal:(if $lookup!=null then $lookup.terminal
                  elif $p.terminal=="cap" and ($p.steps|length)==$at then "cap"
                  else null end)}
     end)}
  end;

def value_score($w;$old;$ref;$p):
  successor_score($w;$old;$ref;$p;"authenticated") as $old_score |
  value_trace($w;$ref;$p) as $v |
  (genuine_end($p)) as $eos |
  ($eos and $old_score.exact and ($w.pending=="stop" or
    ($v.eligible and $v.job.physical and
      ($v.status!="selected" or ($v.job.released and $v.post_period.native))))) as $exact |
  $old_score + {value:$v,literal_exact:($old_score.literal_exact and $eos),
    original_address_exact:$exact,exact:$exact};

def value_arm($w;$old;$ref;$r;$arm):
  [$r.passes[] | value_score($w;$old;$ref;.) +
     {discarded,mismatch_retry,exhaustion_retry}] as $passes |
  {role:$r.role,span:$r.span,attempts:($passes|length),retries:([($passes|length)-1,0]|max),
   steps:([$passes[].steps]|add//0),first:($passes[0]//null),
   returned:($passes[-1]//value_score($w;$old;$ref;{reply:[],steps:[],terminal:$r.terminal})),
   passes:$passes};
