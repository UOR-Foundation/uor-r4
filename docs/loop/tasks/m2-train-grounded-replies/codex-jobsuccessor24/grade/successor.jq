include "physical";
include "guard";
include "addresses";
include "job-guard";

def next_read: .raw[0]==12 or .action=="job_successor_next";
def without_successor: del(.job_successor_receipt);
def inherited_row: del(.passes[].job_successor_receipt);
def one_prompt_address($w;$i):
  (($i|id_ok) and ($w.user_ranges[1]|length)==2 and
   $i >= $w.user_ranges[1][0] and $i+2 < $w.user_ranges[1][1] and
   all([$w.sources.job,$w.sources.home][]; . as $v | $i+2<$v.start or $i>$v.period));

def successor_reference($w;$old;$rival):
  if $w.reached then
    $rival.rival_your_index as $i |
    ($w.prompt|length) as $a |
    need(($rival|keys)==["id","rival_your_index"] and
      one_prompt_address($w;$i) and
      $w.prompt[$i:$i+2]==[2997,1541] and
      ($w.prompt[$i+2]|id_ok) and
      ([0,1,201,435]|index($w.prompt[$i+2]))==null and
      ($i+2<$old.decoy_opener_index or $i>$old.decoy_successor_index) and
      $w.expected[:3]==[2997,1541,435] and
      $old.assistant_opener_index==$a and $old.assistant_successor_index==$a+1;
      "successor rival must be a genuine user Your job with a different following token "+$w.id) |
    {id:$w.id,assistant_your:$a,assistant_job:($a+1),assistant_after_job:($a+2),
     rival_your:$i,rival_job:($i+1),rival_after_job:($i+2),rival_after_token:$w.prompt[$i+2]}
  else
    need($rival==null;"unreached row has successor sidecar "+$w.id) | null
  end;

def verify_connector($w;$p;$i;$source;$lookup):
  $p.steps[$i] as $s |
  (if $p.exhaustion.index==$i then $p.exhaustion else null end) as $empty |
  (if $source+1<($w.prompt|length) then $w.prompt[$source+1] else null end) as $visible |
  if $s==null and $empty==null then
    need($lookup==null and $p.terminal=="cap" and ($p.steps|length)==$i;
      "connector observed past a terminal token cap "+$w.id)
  else
    need(($lookup|type)=="object" and $lookup.index==$i and
      $lookup.incoming_cursor==$source and $lookup.lookup_cursor==$source and
      $lookup.native_ceiling==($w.prompt|length) and ($lookup.native_floor|id_ok) and
      $lookup.native_floor<=$lookup.native_ceiling and
      $lookup.candidate_address==$source+1 and
      $lookup.candidate_token==address_token($w;$p;$i;$source+1) and
      ($lookup.effective_forms|type)=="array" and all($lookup.effective_forms[];id_ok) and
      ($lookup.held_failed_read|type)=="boolean" and
      ($lookup.native_ahead==null or $lookup.native_ahead==$visible) and
      ($lookup.native_next==null or
       ($visible!=null and $lookup.native_next.token==$visible and $lookup.native_next.source==$source+1));
      "native connector lookup leaked the transient ceiling or lost carried source "+$w.id) |
    if $s==null then
      need($empty.incoming_cursor==$source and $empty.lookup_cursor==$source and
        $empty.release_pending==false and $lookup.terminal=="exhausted" and
        $lookup.emitted==null and $lookup.source==null and $lookup.outgoing_cursor==null and
        $lookup.raw==null and $lookup.proposal_raw==null;
        "connector exhaustion has no physical native witness "+$w.id)
    else
      need(($s|next_read|not) and $s.incoming_cursor==$source and $s.lookup_cursor==$source and
        $s.raw[14]==$source and $s.raw[15]==word_at($lookup.native_ahead) and
        $lookup.raw==$s.raw and $lookup.proposal_raw==$s.proposal_raw and
        $lookup.emitted==$s.emitted and $lookup.source==$s.source and
        $lookup.outgoing_cursor==$s.source and
        $lookup.terminal==(if $s.emitted==1 then "eos" else null end);
        "connector selection did not match the ordinary emitted read "+$w.id)
    end
  end;

def no_next_read:
  .lookup_cursor==null and .source==null and .token==null and
  .entry==null and .operator==null and .address_provenance==null and
  .source_successor_index==null and .source_successor_token==null and .connector_lookup==null;

def verify_successor($w;$r;$p;$arm):
  ($w.home_period+2) as $i |
  $p.job_successor_receipt as $t |
  $p.steps[$i] as $s |
  ($p.steps|map(select(next_read))) as $selections |
  need(all($p.steps[]; .proposal_raw[0]!=12);"successor receipt entered the ordinary proposal "+$w.id) |
  if $arm=="predecessor" or (selected_opener($p)|not) or
      ($p.terminal=="cap" and ($p.steps|length)==$i) then
    need($t==null and ($selections|length)==0;"unoffered or cap-ejected successor decision "+$w.id+" "+$arm)
  else
    need($p.job_opener_receipt.source==$r.assistant_your and
      $p.steps[$i-1].raw[21:23]==[$r.assistant_your,2997] and
      $p.steps[$i-1].action=="job_opener_next" and
      $t.arm==$arm and $t.index==$i and $t.form==1223 and
      $t.authenticated_cursor==$r.assistant_your and $t.wrong_cursor==$r.rival_your and
      $t.incoming_cursor==$r.assistant_your and
      $p.reply[:3]==[2997,1541,435] and
      address_token($w;$p;$i;$r.assistant_your)==2997 and
      address_token($w;$p;$i;$r.assistant_job)==1541 and
      address_token($w;$p;$i;$r.assistant_after_job)==435;
      "successor did not follow the authenticated emitted opener and prior assistant tape "+$w.id+" "+$arm) |
    if $arm=="native" then
      need($t.status=="native" and $t.read_ceiling==(($w.prompt|length)+$w.first_period+1) and ($t|no_next_read) and ($selections|length)==0;
        "native path gained an addressed read "+$w.id)
    else
      ($arm=="authenticated") as $auth |
      (if $auth then $r.assistant_your else $r.rival_your end) as $cursor |
      ($cursor+1) as $source |
      (if $auth then 435 else $r.rival_after_token end) as $following |
      (if $auth then "verified_current_assistant_cursor" else "supplied_current_user_cursor" end) as $provenance |
      (($w.prompt|length)+$w.first_period+1) as $ceiling |
      need($t.status=="selected" and ($selections|length)==1 and $s.action=="job_successor_next" and
        $t.lookup_cursor==$cursor and $t.read_ceiling==$ceiling and $source+1<$ceiling and
        $ceiling<=($w.prompt|length)+$i and $t.source==$source and $t.token==1541 and
        $t.entry==opener_operator and $t.operator=="Entry::Next" and $t.address_provenance==$provenance and
        $t.source_successor_index==$source+1 and $t.source_successor_token==$following and
        address_token($w;$p;$i;$cursor)==2997 and
        address_token($w;$p;$i;$source)==1541 and
        address_token($w;$p;$i;$source+1)==$following and
        $s.raw[0]==12 and $s.form==1223 and $s.raw[2]==1223 and
        $s.raw[14]==$r.assistant_your and $s.raw[16:21]==opener_operator and
        $s.raw[21:23]==[$source,1541] and $s.source==$source and $s.attempt_source==$source and
        $s.emitted==1541 and $s.incoming_cursor==$r.assistant_your and $s.lookup_cursor==$r.assistant_your and
        $s.release_pending==false and $s.release_armed==false and
        $s.active_before==null and $s.active_after==null;
        "selected successor lacks a single bounded physical Next "+$w.id+" "+$arm) |
      verify_connector($w;$p;$i+1;$source;$t.connector_lookup)
    end
  end;

def compare_successor($w;$baseline;$candidate;$arm):
  ($w.home_period+2) as $at |
  need(($baseline|del(.passes,.reply,.terminal))==($candidate|del(.passes,.reply,.terminal));
    "candidate changed reader forms, original role or span "+$w.id+" "+$arm) |
  if $w.pending=="stop" then
    need(($candidate|inherited_row)==$baseline;"STOP drift from frozen #4243 "+$w.id+" "+$arm)
  else
    ([$baseline.passes,$candidate.passes]|map(length)|min) as $matching |
    reduce range(0;$matching) as $j (.;
      $baseline.passes[$j] as $a | $candidate.passes[$j] as $b |
      if $b.job_successor_receipt.status=="selected" then
        need($a.steps[:$at]==$b.steps[:$at] and
          ($a|{job_opener_receipt,post_home_receipt,release_receipts,retry_policy})==
          ($b|{job_opener_receipt,post_home_receipt,release_receipts,retry_policy}) and
          (if $a.steps[$at]!=null then
             ($a.steps[$at]|{proposal_raw,stock_token,stock_source})==
             ($b.steps[$at]|{proposal_raw,stock_token,stock_source})
           else $a.exhaustion.index==$at and
                $a.exhaustion.incoming_cursor==$b.steps[$at].incoming_cursor and
                $a.exhaustion.lookup_cursor==$b.steps[$at].lookup_cursor and
                all($b.steps[$at].proposal_raw[]; .==4294967295)
           end);
          "changed pre-intervention words, authenticated opener, or native proposal "+$w.id+" "+$arm)
      else
        need(($b|without_successor)==$a;"unselected attempt changed "+$w.id+" "+$arm)
      end) |
    need(($baseline.passes|length)==($candidate.passes|length) or
      ($matching==1 and $candidate.passes[0].job_successor_receipt.status=="selected" and
       ($baseline.passes[0]|retrying)!=($candidate.passes[0]|retrying));
      "retry count changed without the selected successor and recorded retry "+$w.id+" "+$arm)
  end;

def successor_trace($w;$old;$ref;$p;$arm):
  third_trace($w;$old;$p;"authenticated") as $trace |
  ($w.home_period+2) as $next |
  ($p.steps[$next] // null) as $s |
  ($p.steps[$next+1] // null) as $connector |
  $p.job_successor_receipt as $receipt |
  $trace + {
    successor:($trace.successor + {
      receipt:$receipt,authentic_source:$ref.assistant_job,decoy_source:$ref.rival_job,
      authentic_address:($s.emitted==1541 and $s.source==$ref.assistant_job),
      rival_address:($s.emitted==1541 and $s.source==$ref.rival_job),
      selected_address:($receipt.status=="selected" and $s.source==$receipt.source),
      decoy_token:tok(1541),rival_following:tok($ref.rival_after_token)
    }),
    connector:($trace.connector + {
      native: ($connector!=null and ($connector|next_read|not)),
      carried_source:$connector.incoming_cursor,
      native_lookup:$receipt.connector_lookup,
      native_is:($connector.emitted==435 and ($connector|next_read|not))
    }),
    first_original_value:($trace.first_original_value + {
      typed_entry:($p.steps[$next+2].action=="entry_latch"),
      qualified:($trace.connector.literal_is and $trace.successor.literal_job and $trace.opener.same_token and
                   $trace.first_original_value.original_address and $p.steps[$next+2].action=="entry_latch")
    }),
    original_period:($trace.original_period + {
      qualified:($trace.original_period.original_address and $p.steps[$w.third_period].action=="continue")
    })
  };

def successor_score($w;$old;$ref;$p;$arm):
  full_score($w;$old;$p;"authenticated") as $base |
  if $base.third==null then $base
  else
    successor_trace($w;$old;$ref;$p;$arm) as $t |
    $base + {third:$t,authenticated_full_exact:
      ($base.exact and $t.opener.authentic_address and $t.successor.authentic_address)}
  end;

def successor_arm($w;$old;$ref;$x;$arm):
  [$x.passes[] | successor_score($w;$old;$ref;.;$arm) +
    {discarded, mismatch_retry, exhaustion_retry}] as $passes |
  {role:$x.role,span:$x.span,attempts:($passes|length),retries:([($passes|length)-1,0]|max),
   steps:([$passes[].steps]|add//0),first:($passes[0]//null),
   returned:($passes[-1]//successor_score($w;$old;$ref;{reply:[],steps:[],terminal:$x.terminal};$arm)),
   per_attempt:$passes};
