include "common";
include "events";

def slot_beats($a;$b;$precise):
  if $b==null then true
  else
    ($a.right*($b.right+$b.wrong+1)) as $x |
    ($b.right*($a.right+$a.wrong+1)) as $y |
    if $precise and $x!=$y then $x>$y
    elif $precise and ($a.entry[0]==1)!=($b.entry[0]==1) then $a.entry[0]!=1
    elif $a.right!=$b.right then $a.right>$b.right
    else $a.slot<$b.slot end
  end;
def best($slots;$precise):
  reduce $slots[] as $s (null; if slot_beats($s;.;$precise) then $s else . end);
def row_beats($a;$b):
  ($a.right*($b.right+$b.wrong+1)) as $x |
  ($b.right*($a.right+$a.wrong+1)) as $y |
  $x>$y or ($x==$y and $a.entry[0]!=1 and $b.entry[0]==1);
def select_row($rows;$reads):
  reduce $rows[] as $r (null;
    best([$r.entries[]|select(.status=="qualified")];$reads.precise) as $s |
    if $s==null then .
    elif .==null or ($reads.across and row_beats($s;.slot)) then {row:$r,slot:$s}
    else . end);
def position_keys($lookup;$symbols):
  ([{tier:"own",history:$lookup.history,tail:row_tail($symbols[-1];$lookup.ahead;"own")}]
   + if $symbols[-1]==4096 and $lookup.ahead!=null then
      (if $lookup.reads.tail_row then
       [{tier:"tail",history:row_history($symbols;"tail"),tail:$lookup.ahead}]
       else [] end)
      + [{tier:"shared",history:$lookup.history,tail:4294967294}]
      else [] end) as $tiers |
  [(if $lookup.empty_read then true,false else false end) as $empty |
    $tiers[] | .+{empty:$empty}];
def row_key: {tier,form,form_index,history,tail,empty};
def traverse($lookup;$symbols):
  reduce position_keys($lookup;$symbols)[] as $tier ({next:0,win:null};
    if .win!=null then .
    else
      .next as $next |
      ($lookup.forms|length) as $form_count |
      [$lookup.rows[$next:$next+$form_count][]|select(.stage=="answer" and
        ({tier,history,tail,empty}==$tier))] as $answers |
      select_row($answers;$lookup.reads) as $winner |
      (if $winner!=null and ($lookup.reads.across|not) then $winner.row.form_index+1
       else $form_count end) as $read |
      require(($answers|length)==$read and
       all(range(0;$read); . as $i|$answers[$i].form_index==$i and $answers[$i].form==$lookup.forms[$i]);
       "post-home row traversal changed") |
      {next:($next+$read),win:$winner}
    end);
def source_attribution($lookup;$selected;$agree):
  best([$selected.row.entries[] | select(.source!=null and .token==1 and
    .right >= (if $lookup.reads.explain then 1 else 2 end))];$lookup.reads.precise).source as $native |
  if $native==null and $lookup.reads.agree then
    [range(0;$agree|length) as $i | $agree[$i] |
       {i:$i,source:best([.entries[]|select(.source!=null and .token==1 and .right>=2)];$lookup.reads.precise).source}
       | select(.source!=null)][0] as $first |
    require(all(range(0;$agree|length); . as $i | $agree[$i] | .stage=="agreement" and
           .form_index==$i and .form==$lookup.forms[$i] and
           ({tier,history,tail,empty}==($selected.row|{tier,history,tail,empty}))) and
       (if $first==null then ($agree|length)==($lookup.forms|length)
        else ($agree|length)==$first.i+1 end); "post-home EOS agreement changed") |
     $first.source
   else require($agree==[];"unexpected EOS agreement rows") | $native end;

def verify_release($d;$pass;$name):
  $pass.home_span.release_index as $i | $pass.home_release_lookup as $lookup |
  require(($lookup==null)==($i==null);"release consumption not accounted for \($name)") |
  if $i==null then .
  else
    $pass.steps[$i] as $step |
    ($d.prompt+$pass.reply[:$i]) as $context |
    ($pass.steps[$i-1].source) as $cursor |
    ($pass.steps[:$i]|history_symbols(.)) as $symbols |
    require($i>0 and $lookup.index==$i and $lookup.state=="nothing" and
      $lookup.forms==$lookup.original_forms and $lookup.forms[0]==1223 and
      $lookup.home_already_present==($lookup.original_forms|index(1553)!=null) and
      $lookup.history==row_history($symbols;"own") and
      $lookup.incoming_cursor==$cursor and $lookup.lookup_cursor==$cursor and
      $lookup.ahead==(if $cursor!=null then $d.prompt[$cursor+1] else null end) and
      $lookup.empty_read==$pass.empty_read and
      $lookup.missed_before==any($pass.miss_events[];.index<$i) and
      $lookup.missed_after_forms==any($pass.miss_events[];.index<=$i) and
      ($lookup.reads|keys)==["across","agree","explain","precise","tail_row"] and
      all($lookup.reads[];type=="boolean") and
      (if $step==null then $pass.exhaustion.index==$i and $pass.exhaustion.lookup_cursor==$cursor
       else $step.raw==$step.proposal_raw and $step.source==$step.stock_source and
            $step.emitted==$step.stock_token and $step.lookup_cursor==$cursor end);
      "post-home lookup changed fixed history, cursor or emission \($name)") |
    require(all($lookup.rows[]; . as $row |
      (.stage|IN("answer","agreement")) and (.present|type)=="boolean" and
      (.present or .entries==[]) and ([.entries[].slot]==([.entries[].slot]|unique)) and
      all(.entries[]; . as $s |
        ($s.slot|is_u32) and ($s.entry|length)==5 and all($s.entry[];is_u32) and
        ($s.entry[0]|IN(1,2,3,4)) and ($s.right|is_u32) and $s.right>0 and ($s.wrong|is_u32) and
        ($s.right+$s.wrong)<67108864 and valid_source($context;$s.source) and
        (if $s.entry[0]==1 then $s.source==null and $s.token==$s.entry[4]
         elif $s.source==null then $s.token==null else $s.token==$context[$s.source] end) and
        $s.status==(if $s.right<2 then "below_threshold"
             elif $s.token==null then "unreadable"
             elif $s.token!=1 then "rejected_non_eos" else "qualified" end)));
      "post-home native row eligibility differs \($name)") |
    traverse($lookup;$symbols) as $seen |
    if $seen.win==null then
      require($lookup.winner==null and $lookup.rows[$seen.next:]==[] and
       (if $step==null then $lookup.outcome=="exhausted"
        else $lookup.outcome=="ladder" and $step.kind==2 end);
       "post-home release suppressed or replaced native fallback \($name)")
    else
      $lookup.winner as $win |
      source_attribution($lookup;$seen.win;$lookup.rows[$seen.next:]) as $source |
      require($step!=null and $lookup.outcome=="form" and ($win|row_key)==($seen.win.row|row_key) and
       $win.entry==$seen.win.slot.entry and $win.token==1 and $win.source==$source and
       $step.raw[:6]==[(if $win.tier=="own" then 0 else 1 end),$win.form_index,$win.form,
        (if $lookup.empty_read then 1 else 0 end),(if $win.empty then 1 else 0 end),$win.tail] and
       $step.raw[6:14]==$win.history and $step.entry==$win.entry and $step.emitted==1 and $step.source==$source;
       "post-home release did not select the eligible native EOS \($name)")
    end
  end;
