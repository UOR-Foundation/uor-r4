include "physical";
include "guard";

def opener_operator: [3,0,0,0,0];
def without_opener: del(.job_opener_receipt);
def selected_opener($p): $p.job_opener_receipt.status=="selected";
def retrying: (.mismatch_retry.retry==true or .exhaustion_retry.retry==true);
def special_read: .raw[0]==11 or .action=="job_opener_next";
def word_at($value): $value // 4294967295;
def no_opener_read:
  .source==null and .lookup_cursor==null and .token==null and .entry==null and
  .source_successor_index==null and .source_successor_token==null and
  .operator==null and .address_provenance==null;

def verify_job($w;$r;$p;$arm):
  ($w.home_period+1) as $at |
  $p.job_opener_receipt as $t |
  $p.steps[$at] as $s |
  $p.steps[0] as $start |
  ($start.raw[0]<=1 and $start.raw[2]==1223 and $start.raw==$start.proposal_raw and
   $start.action=="before_slot" and $p.reply[:3]==[2997,1541,435]) as $first_job_form |
  ($p.steps|map(select(special_read))) as $reads |
  need(all($p.steps[]; .proposal_raw[0]!=11) and
       ($p.steps|length)<=$budget and
       ($p.terminal!="cap" or ($p.steps|length)==$budget) and
       ($p.discarded==($p|retrying));
       "forged proposal, truncation or discarded attempt "+$w.id) |
  if $arm=="predecessor" or $w.pending=="stop" or $p.post_home_receipt==null then
    need($t==null and ($reads|length)==0;
         "unoffered, early or budget-ejected opener "+$w.id+" "+$arm)
  else
    need(($t|type)=="object" and $t.arm==$arm and $t.index==$at and $t.form==1223;
         "wrong opener tag, form or boundary "+$w.id+" "+$arm) |
    if ($first_job_form|not) then
      need($t.status=="ineligible" and ($t|no_opener_read) and $t.read_ceiling==null and
           $t.original_assistant_opener_form==null and $t.authenticated_source==null and
           $t.wrong_source==null and ($reads|length)==0;
           "first JOB form failed authentication "+$w.id+" "+$arm)
    else
      need($t.original_assistant_opener_form==$start.raw[2] and
           $t.authenticated_source==$r.assistant_opener_index and $t.wrong_source==$r.decoy_opener_index and
           $t.read_ceiling==($w.prompt|length)+$w.first_period+1;
           "wrong opener physical references or isolated read ceiling "+$w.id+" "+$arm) |
      if $arm=="native" then
      need($t.status=="native" and ($t|no_opener_read) and ($reads|length)==0;
           "native control must remain lookup-only "+$w.id)
      else
      (if $arm=="authenticated" then $r.assistant_opener_index else $r.decoy_opener_index end) as $source |
      (if $arm=="authenticated" then $r.assistant_successor_token_id else $r.decoy_successor_token_id end) as $successor |
      (if $arm=="authenticated" then "verified_current_assistant_trace" else "supplied_original_user_address" end) as $provenance |
      need($t.status=="selected" and ($reads|length)==1 and $s.action=="job_opener_next" and
           $t.source==$source and $t.lookup_cursor==$source-1 and $t.token==2997 and
           $t.source_successor_index==$source+1 and $t.source_successor_token==$successor and
           $t.entry==opener_operator and $t.operator=="Entry::Next" and $t.address_provenance==$provenance and
           $source+1<$t.read_ceiling and $t.read_ceiling<=($w.prompt|length)+$at and
           address_token($w;$p;$at;$source)==2997 and address_token($w;$p;$at;$source+1)==$successor and
           $s.raw[0]==11 and $s.form==1223 and $s.raw[2]==1223 and $s.raw[16:21]==opener_operator and
           $s.raw[21]==$source and $s.raw[22]==2997 and $s.source==$source and $s.emitted==2997 and
           $s.attempt_source==$source and
           $s.raw[14]==word_at($s.lookup_cursor) and $s.lookup_cursor==$w.sources.home.period and
           $s.release_pending and $s.release_armed==false;
           "chosen opener lacks single authenticated physical Next read "+$w.id+" "+$arm) |
      if $p.steps[$at+1]==null then
        need((($p.terminal=="exhausted" and $p.exhaustion.index==$at+1 and
               $p.exhaustion.incoming_cursor==$source and $p.exhaustion.lookup_cursor==$source and
               $p.exhaustion.release_pending==false) or
              ($p.terminal=="cap" and ($p.steps|length)==$budget and $p.exhaustion==null));
             "missing outgoing cursor on native successor exhaustion "+$w.id+" "+$arm)
      else
        $p.steps[$at+1] as $next |
        need($next.incoming_cursor==$source and $next.lookup_cursor==$source and
             $next.raw[14]==$source and $next.raw[15]==
               (if $source+1<($w.prompt|length) then $successor else 4294967295 end);
             "opener source did not carry to the next native decision "+$w.id+" "+$arm)
      end
      end
    end
  end;

def compare_job($w;$native;$other;$arm):
  ($w.home_period+1) as $at |
  need(($native|del(.passes,.reply,.terminal))==($other|del(.passes,.reply,.terminal));
       "changed role/source/reader forms "+$w.id+" "+$arm) |
  if $w.pending=="stop" then
    need(($native|.passes|map(without_opener))==($other|.passes|map(without_opener)) and
         $native.reply==$other.reply and $native.terminal==$other.terminal;
         "STOP drift relative to frozen #4240 "+$w.id+" "+$arm)
  else
    ($native.passes|length) as $np | ($other.passes|length) as $op |
    ([$np,$op]|min) as $matching |
    reduce range(0;$matching) as $i (.;
      $native.passes[$i] as $a | $other.passes[$i] as $b |
      need($a.steps[:$at]==$b.steps[:$at] and $a.release_receipts==$b.release_receipts and
           $a.retry_policy==$b.retry_policy and $a.post_home_receipt==$b.post_home_receipt;
           "changed raw token/source/form/carry/first release before home "+$w.id+" "+$arm+" attempt "+($i|tostring)) |
      if selected_opener($b) then
        need($a.steps[$at]==null or
             ($a.steps[$at].proposal_raw==$b.steps[$at].proposal_raw and
              $a.steps[$at].stock_token==$b.steps[$at].stock_token and
              $a.steps[$at].stock_source==$b.steps[$at].stock_source);
             "changed ordinary proposal at selected boundary "+$w.id+" "+$arm)
      else
        need(($a|without_opener)==($b|without_opener);
             "unselected attempt changed "+$w.id+" "+$arm)
      end
    ) |
    need($np==$op or ($matching==1 and selected_opener($other.passes[0]) and
                       ($native.passes[0]|retrying)!=($other.passes[0]|retrying));
         "retry cardinality changed without a selected opener and recorded retry "+$w.id+" "+$arm)
  end;
