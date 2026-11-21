include "common";

def arms: ["baseline","nothing","home"];
def prior_projection: .passes |= map(del(.form_lookup));
def copied_period($prompt):
  (.action|IN("entry_latch","continue")) and .emitted==16
  and .source!=null and .source==.attempt_source and $prompt[.source]==16;
def lookup_coordinates: {index,incoming_cursor,lookup_cursor,ahead,history,original_forms,
                         home_already_present,empty_read,missed_before,reads};
def row_key: [.tier,.form,.history,.tail,.empty];
def same_row: del(.form_index,.stage) | .entries |= map(del(.status));
def better_slot($a;$b;$precise):
  if $b==null then true
  elif $precise then
    ($a.right * ($b.right+$b.wrong+1)) as $x |
    ($b.right * ($a.right+$a.wrong+1)) as $y |
    if $x!=$y then $x>$y
    elif ($a.entry[0]==1)!=($b.entry[0]==1) then $a.entry[0]!=1
    elif $a.right!=$b.right then $a.right>$b.right
    else $a.slot<$b.slot end
  elif $a.right!=$b.right then $a.right>$b.right
  else $a.slot<$b.slot end;
def best_slot($slots;$precise):
  reduce $slots[] as $s (null; if better_slot($s;.;$precise) then $s else . end);
def beats_across($a;$b):
  $b==null or (
    ($a.slot.right * ($b.slot.right+$b.slot.wrong+1)) as $x |
    ($b.slot.right * ($a.slot.right+$a.slot.wrong+1)) as $y |
    $x>$y or ($x==$y and $a.slot.entry[0]!=1 and $b.slot.entry[0]==1));
def expected_winner($rows;$reads):
  reduce $rows[] as $r (null;
    (best_slot([$r.entries[]|select(.status=="qualified")];$reads.precise)) as $slot |
    if $slot==null then .
    elif .==null then {row:$r,slot:$slot}
    elif $reads.across and beats_across({slot:$slot};.) then {row:$r,slot:$slot}
    else . end);
def tier_keys($lookup):
  ([{tier:"own",history:$lookup.history,tail:($lookup.ahead // 4294967294)}]
   + (if $lookup.ahead==null then []
      else (if $lookup.reads.tail_row then
        [{tier:"tail",history:[0,0,0,0,0,0,0,0],tail:$lookup.ahead}]
        else [] end)
        + [{tier:"shared",history:$lookup.history,tail:4294967294}]
      end)) as $tiers |
  [(if $lookup.empty_read then true,false else false end) as $empty |
    $tiers[] | . + {empty:$empty}];
def expected_rows($lookup):
  reduce tier_keys($lookup)[] as $tier ({done:false,pos:0,winner:null};
    if .done then .
    else
      .pos as $pos |
      ($lookup.forms|length) as $count |
      [$lookup.rows[$pos:($pos+$count)][] | select(.stage=="answer" and
        ({tier,history,tail,empty}==$tier))] as $answers |
      (expected_winner($answers;$lookup.reads)) as $won |
      (if $won!=null and ($lookup.reads.across|not)
       then $won.row.form_index+1 else $count end) as $used |
      require(($answers|length)==$used and
         all(range(0;$used); . as $i |
         $answers[$i].form_index==$i and $answers[$i].form==$lookup.forms[$i]);
         "answer row traversal differs") |
      .pos += $used | .done=($won!=null) | .winner=$won
    end);
def audit_lookup($d;$pass;$at;$arm;$lookup;$name):
  $lookup.index as $i |
  ($d.prompt + $pass.reply[:$i]) as $context |
  $pass.steps[$i] as $step |
  require($lookup.state==$arm and $lookup.index==$at.index and
     $lookup.incoming_cursor==$at.incoming_cursor and $lookup.lookup_cursor==$at.lookup_cursor and
     $lookup.incoming_cursor==$lookup.lookup_cursor and $d.prompt[$lookup.incoming_cursor]==16 and
     $lookup.ahead==$d.prompt[$lookup.lookup_cursor+1] and $lookup.empty_read==$pass.empty_read
     and ($lookup.history|length)==8 and all($lookup.history[];is_u32)
     and ($lookup.original_forms[0]==1223) and
     ($lookup.home_already_present==($lookup.original_forms|index(1553)!=null)) and
     $lookup.forms==(if $arm=="home" then [1553] else $lookup.original_forms end);
     "decision changed non-form lookup state \($name)") |
  require(($lookup.reads|keys)==["across","agree","explain","precise","tail_row"] and
     all($lookup.reads[];type=="boolean") and ($lookup.missed_before|type)=="boolean";
     "malformed lookup flags \($name)") |
  require(all($lookup.rows[];
    (.stage|IN("answer","agreement")) and (.present|type)=="boolean" and
    (.present or .entries==[]) and
    ([.entries[].slot] == ([.entries[].slot]|unique)) and
    (.form==$lookup.forms[.form_index]) and
    all(.entries[]; . as $s |
      ($s.entry|length)==5 and all($s.entry[];is_u32) and ($s.entry[0]|IN(1,2,3,4)) and
      ($s.slot|is_u32) and ($s.right|is_u32) and $s.right>0 and ($s.wrong|is_u32) and
      ($s.right+$s.wrong)<67108864 and
      valid_source($context;$s.source) and
      (if $s.entry[0]==1 then $s.token==$s.entry[4] and $s.source==null
       elif $s.entry[0]==3 then $s.token==$lookup.ahead and
        $s.source==(if $lookup.ahead==null then null else $lookup.lookup_cursor+1 end)
       elif $s.source==null then $s.token==null
       else $s.token==$context[$s.source] end)));
    "invalid candidate words or resolved source \($name)") |
  require(all($lookup.rows[]; . as $r | all($r.entries[]; . as $s |
    .status==(if .right<2
              then "below_threshold"
              elif .token==null then "unreadable"
              elif $arm=="nothing" and .token!=1 then "rejected_non_eos"
              else "qualified" end)));
    "invalid candidate eligibility \($name)") |
  (expected_rows($lookup)) as $traversal |
  $traversal.winner as $expected |
  $lookup.winner as $winner |
  [$lookup.rows[:$traversal.pos][] |
       best_slot([.entries[]|select(.right>=2)];$lookup.reads.precise) |
       select(.!=null and (.entry[0]|IN(2,4)) and .token==null)] as $misses |
  require($lookup.missed_after_forms==($lookup.missed_before or ($misses|length)>0);
     "empty read rule changed \($name)") |
  require(if $expected==null then
       $winner==null and $lookup.rows[$traversal.pos:]==[] and
       (if $step==null then $lookup.outcome=="exhausted"
        else $lookup.outcome=="ladder" and $step.kind==2 and
             $step.proposal_raw[6:14]==$lookup.history end)
     else
       $winner!=null and $step!=null and $lookup.outcome=="form" and
       ($winner|row_key)==($expected.row|row_key) and
       $winner.form_index==$expected.row.form_index and $winner.entry==$expected.slot.entry and
       $winner.token==$expected.slot.token and
       $step.proposal_raw[:6]==[(if $winner.tier=="own" then 0 else 1 end),$winner.form_index,
           $winner.form,(if $lookup.empty_read then 1 else 0 end),
           (if $winner.empty then 1 else 0 end),$winner.tail] and
       $step.proposal_raw[6:14]==$winner.history and $step.entry==$winner.entry and
       $step.stock_token==$winner.token and $step.stock_source==$winner.source
     end; "native winner or fallback does not follow the rows \($name)") |
  if $expected==null then .
  else
    $lookup.rows[$traversal.pos:] as $agreement |
    (best_slot([$expected.row.entries[] | select(.source!=null and .token==$winner.token and
       .right>=(if $lookup.reads.explain then 1 else 2 end))];$lookup.reads.precise).source) as $own_source |
    require(if $lookup.reads.agree and $own_source==null then
      all(range(0;$agreement|length); . as $j | $agreement[$j] |
          .stage=="agreement" and .form_index==$j and
          (.tier== $winner.tier and .history==$winner.history and
           .tail==$winner.tail and .empty==$winner.empty)) and
      ([$agreement[] | best_slot([.entries[] | select(.source!=null and
         .token==$winner.token and .right>=2)];$lookup.reads.precise).source |
         select(.!=null)]) as $sources |
      $winner.source==$sources[0] and (if ($sources|length)>0 then
         any($agreement[-1].entries[];.source==$sources[0] and .token==$winner.token and .right>=2)
         else ($agreement|length)==($lookup.forms|length) end)
      else $agreement==[] and $winner.source==$own_source end;
      "native source attribution changed \($name)")
  end;

def native_emission:
  .raw==.proposal_raw and .source==.stock_source and .emitted==.stock_token;
def validate_pass($d;$pass;$arm;$i;$base;$name):
  $d.prompt as $prompt |
  ($pass.steps | map(select(.release_armed)) | first // null) as $period |
  ($pass.steps | map(select(.release_pending)) | first // $pass.exhaustion | select(.release_pending) // null) as $decision |
  ($pass.form_lookup) as $lookup |
  validate_steps($prompt;$pass;$name) |
  require($pass.terminal==expected_terminal($pass.reply) and ($pass.missed|type)=="boolean"
     and $pass.empty_read==($i==1) and all($pass.steps[]; .empty_pass==(if $i==1 then 1 else 0 end))
     and (if $pass.terminal=="exhausted" then
         $pass.exhaustion!=null and $pass.exhaustion.index==($pass.reply|length) and
         $pass.exhaustion.incoming_cursor==$pass.steps[-1].source and
         $pass.exhaustion.lookup_cursor==$pass.exhaustion.incoming_cursor and
         $pass.exhaustion.release_pending==($pass.steps[-1].release_armed // false) and
         $pass.release_pending_at_end==false
       else $pass.exhaustion==null and
            $pass.release_pending_at_end==($pass.steps[-1].release_armed // false) end);
     "retry or exhaustion fields differ \($name)") |
  require(([$pass.steps[]|select(.release_armed)]|length)<=1 and
     ([$pass.steps[]|select(.release_pending)]|length)<=1 and
     (if $decision==null then $lookup==null
      else $period!=null and $lookup!=null and $decision.index==$period.index+1 end);
     "invalid one-decision boundary \($name)") |
  require(all(range(0;$pass.steps|length); . as $j | $pass.steps[$j] |
     .incoming_cursor==.lookup_cursor and .cursor==.lookup_cursor and
     .release_armed==copied_period($prompt) and
     .release_pending==(if $j==0 then false else $pass.steps[$j-1].release_armed end) and
     .release_consumed==(.release_pending and $arm!="baseline") and
     (.proposal_raw|length)==23 and all(.proposal_raw[];is_u32) and
     .proposal_raw[:21]==.raw[:21] and (.proposal_raw[21]|word_option)==.stock_source and
     .proposal_raw[22]==.stock_token and valid_source($prompt+$pass.reply[:$j];.stock_source) and
     (.stock_source==null or ($prompt+$pass.reply[:$j])[.stock_source]==.stock_token) and
     (if $decision!=null and $j>=$decision.index then
          native_emission and .active_before==null and .active_after==null and
          .attempt_source==null and (.action|IN("released","native_eos"))
      else true end) and
     (if .form_index==null then .fallback
      elif $lookup!=null and $j==$lookup.index then .form==$lookup.forms[.form_index]
      elif $lookup!=null then .form==$lookup.original_forms[.form_index]
      else true end));
     "copy or native emission state differs \($name)") |
  require($pass.exhaustion==null or
      $pass.exhaustion.release_consumed==($pass.exhaustion.release_pending and $arm!="baseline");
      "invalid exhausted state consumption \($name)") |
  if $lookup==null then
    require($pass==$base; "pass changed without intervention \($name)")
  else
    require($base.form_lookup!=null and
       ($lookup|lookup_coordinates)==($base.form_lookup|lookup_coordinates) and
       $pass.steps[:$lookup.index]==$base.steps[:$lookup.index] and
       $pass.reply[:$lookup.index]==$base.reply[:$lookup.index];
       "genuine pre-decision history changed \($name)") |
    audit_lookup($d;$pass;$decision;$arm;$lookup;$name) |
    (INDEX($base.form_lookup.rows[];row_key|tojson)) as $existing |
    require(all($lookup.rows[]; . as $r | $existing[($r|row_key|tojson)] as $old |
       $old==null or ($old|same_row)==($r|same_row));
       "frozen same-address candidate payload changed \($name)")
  end |
  {terminal:$pass.terminal,discarded:$pass.discarded,period:$period,
   lookup:$lookup,emission:(if $lookup==null then null else $pass.steps[$lookup.index] end)};

def audit_arm($d;$arm;$trace;$base):
  ($trace.passes|length) as $n |
  require(($n==1 or $n==2) and $trace.empty_read_retry==($n==2) and
     $trace.passes[0].missed==($n==2) and $trace.passes[-1].reply==$trace.reply and
     $trace.passes[-1].steps==$trace.steps and $n==($base.passes|length);
     "retained or retry projection differs \($d.id)/\($arm)") |
  [range(0;$n) as $i |
    $trace.passes[$i] as $pass |
    require($pass.discarded==($i==0 and $n==2); "wrong retry disposition \($d.id)/\($arm)/\($i)") |
    validate_pass($d;$pass;$arm;$i;$base.passes[$i];"\($d.id)/\($arm)/\($i)")];

only_document("dispatch";$dispatch) as $d |
only_document("prior";$prior) as $old |
only_document("predictions";$predictions) as $p |
([$d.rows[].id]|sort) as $ids |
require(($d|keys)==["home_form","job_form","rows"] and $d.job_form==1223 and $d.home_form==1553
   and $ids==($ids|unique) and $ids==([$old[].id]|sort) and $ids==([$p[].id]|sort);
   "dispatch, prior and prediction identities differ") |
(INDEX($old[];.id)) as $old_by_id | (INDEX($p[];.id)) as $by_id |
[$d.rows[] as $r |
  $by_id[$r.id] as $prediction | $old_by_id[$r.id] as $baseline |
  require(($r + {job_entry_start:$r.job_entry_start}|keys)==["id","job_entry_start","ordinary_reply","prompt","role"] and
      ($prediction|keys)==["baseline","home","id","nothing","prompt"] and
      all($r.prompt[];is_u32) and all($r.ordinary_reply[];is_u32) and
      (if $r.role=="job" then ($r.job_entry_start|is_u32) and $r.job_entry_start<($r.prompt|length)
       else $r.role=="home" and $r.job_entry_start==null end) and
      $r.prompt==$prediction.prompt and $r.prompt==$baseline.prompt and
      ($prediction.baseline|prior_projection)==$baseline.baseline;
      "baseline or writer input differs \($r.id)") |
  {id:$r.id,arms:(reduce arms[] as $arm ({}; .[$arm]=
      audit_arm($r;$arm;$prediction[$arm];$prediction.baseline)))}] |
{reached:length,rows:.}
