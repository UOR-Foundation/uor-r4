include "common";
include "events";
include "lookup";

def configured_targets($policy):
  if $policy|IN("eos-nothing","eos-neutral") then [{form:9,token:1}]
  elif $policy|IN("job-nothing","job-neutral") then [{form:1223,token:2997}]
  elif $policy|IN("both-neutral","both-neutral-reversed") then [{form:9,token:1},{form:1223,token:2997}]
  else [] end;
def eos_mask($policy): $policy|IN("baseline","eos-nothing","job-nothing");
def matching_sources($slots;$token;$min):
  [$slots[]|select(.source!=null and .token==$token and .right>=$min)];
def chosen_source($lookup;$selected;$agreement):
  $selected.slot.token as $token |
  best(matching_sources($selected.row.entries;$token;(if $lookup.reads.explain then 1 else 2 end));
       $lookup.reads.precise).source as $own |
  if $own==null and $lookup.reads.agree then
    [range(0;$agreement|length) as $i | $agreement[$i] |
       {i:$i,source:best(matching_sources(.entries;$token;2);$lookup.reads.precise).source}
       | select(.source!=null)][0] as $first |
    require(all(range(0;$agreement|length); . as $i | $agreement[$i] | .stage=="agreement" and
           .form_index==$i and .form==$lookup.forms[$i] and
           ({tier,history,tail,empty}==($selected.row|{tier,history,tail,empty}))) and
       (if $first==null then ($agreement|length)==($lookup.forms|length)
        else ($agreement|length)==$first.i+1 end); "post-home agreeing rows changed") |
    $first.source
  else require($agreement==[];"unexpected post-home agreement rows") | $own end;
def slot_status($slot;$masked):
  if $slot.right<2 then "below_threshold"
  elif $slot.token==null then "unreadable"
  elif $masked and $slot.token!=1 then "rejected_non_eos"
  else "qualified" end;
def stocked_key: [.tier,.form,.history,.tail,.empty];
def row_payload: {present,entries:(.entries|map(del(.status)))};
def verify_native($d;$pass;$policy;$at;$name):
  $pass.home_release_lookup as $lookup | $pass.steps[$at] as $step |
  ($d.prompt+$pass.reply[:$at]) as $context |
  history_symbols($pass.steps[:$at]) as $symbols |
  $pass.steps[$at-1].source as $cursor |
  eos_mask($policy) as $masked |
  require($lookup.index==$at and $lookup.state==(if $masked then "nothing" else "neutral" end) and
    $lookup.forms[0]!=null and $lookup.original_forms[0]==1223 and
    $lookup.home_already_present==($lookup.original_forms|index(1553)!=null) and
    $lookup.history==row_history($symbols;"own") and
    $lookup.incoming_cursor==$cursor and $lookup.lookup_cursor==$cursor and
    $lookup.ahead==(if $cursor!=null then $d.prompt[$cursor+1] else null end) and
    $lookup.empty_read==$pass.empty_read and
    $lookup.missed_before==any($pass.miss_events[];.index<$at) and
    $lookup.missed_after_forms==any($pass.miss_events[];.index<=$at) and
    ($lookup.reads|keys)==["across","agree","explain","precise","tail_row"] and
    all($lookup.reads[];type=="boolean") and
    (if $step==null then $pass.exhaustion.index==$at and $pass.exhaustion.lookup_cursor==$cursor
     else $step.raw==$step.proposal_raw and $step.source==$step.stock_source and
        $step.emitted==$step.stock_token and $step.lookup_cursor==$cursor end);
    "post-home lookup altered fixed history, cursor or emission \($name)") |
  require(all($lookup.rows[]; . as $row |
    (.stage|IN("answer","agreement")) and (.present|type)=="boolean" and
    (.present or .entries==[]) and ([.entries[].slot]==([.entries[].slot]|unique)) and
    all(.entries[]; . as $s |
        ($s.slot|is_u32) and ($s.entry|length)==5 and all($s.entry[];is_u32) and
        ($s.entry[0]|IN(1,2,3,4)) and ($s.right|is_u32) and $s.right>0 and ($s.wrong|is_u32) and
        ($s.right+$s.wrong)<67108864 and valid_source($context;$s.source) and
        (if $s.entry[0]==1 then $s.source==null and $s.token==$s.entry[4]
         elif $s.entry[0]==3 then
           $s.source==(if $cursor!=null and $cursor+1<($d.prompt|length) then $cursor+1 else null end) and
           $s.token==(if $s.source==null then null else $d.prompt[$s.source] end)
         elif $s.source==null then $s.token==null else $s.token==$context[$s.source] end) and
        $s.status==slot_status($s;$masked)));
     "native mask or slot eligibility differs \($name)") |
  traverse($lookup;$symbols) as $seen |
  if $seen.win==null then
     require($lookup.winner==null and $lookup.rows[$seen.next:]==[] and
       (if $step==null then $lookup.outcome=="exhausted"
        else $lookup.outcome=="ladder" and $step.kind==2 end);
       "native fallback replaced or mislabeled \($name)")
  else
     $lookup.winner as $winner |
     chosen_source($lookup;$seen.win;$lookup.rows[$seen.next:]) as $source |
     require($step!=null and $lookup.outcome=="form" and
       ($winner|row_key)==($seen.win.row|row_key) and $winner.entry==$seen.win.slot.entry and
       $winner.token==$seen.win.slot.token and $winner.source==$source and
       $step.raw[:6]==[(if $winner.tier=="own" then 0 else 1 end),$winner.form_index,$winner.form,
        (if $lookup.empty_read then 1 else 0 end),(if $winner.empty then 1 else 0 end),$winner.tail] and
       $step.raw[6:14]==$winner.history and $step.entry==$winner.entry and
       $step.emitted==$winner.token and $step.source==$source;
       "emitted result did not come from the winning native row \($name)")
  end;

def expected_forms($forms;$reverse):
  if ($reverse|not) then $forms
  else $forms|map(if .==9 then 1223 elif .==1223 then 9 else . end) end;
def job_anchor($pass):
  $pass.steps[0].proposal_raw as $raw |
  if $raw==null then null else
    {observed_form:($raw[2]|word_option),observed_entry:$raw[16:21],
     observed_token:$raw[22],observed_source:($raw[21]|word_option),
     same_native_opener:($raw[2]==1223 and $raw[16:21]==[1,0,0,0,2997] and
                         $raw[22]==2997 and $raw[21]==4294967295)}
  end;
def placement_key($placement):
  ["own",$placement.form,$placement.history,$placement.tail,$placement.empty];
def planted_payload($placement):
  {present:true,entries:[{slot:0,entry:$placement.entry,right:$placement.right,
                          wrong:$placement.wrong,token:$placement.entry[4],source:null}]};
def verify_positions($probe;$lookup;$old;$policy;$symbols;$name):
  configured_targets($policy) as $allowed |
  [$probe.placements[]|{form,token:.entry[4]}] as $observed |
  [$probe.placements[]|select(.status=="installed")] as $installed |
  ($policy=="both-neutral-reversed" and ($installed|length)==2) as $reverse |
  ($old.home_release_lookup) as $prior |
  (INDEX($prior.rows[]?;stocked_key|tojson)) as $previous |
  require(($observed|sort_by(.form))==($allowed|sort_by(.form)) and
      $probe.original_forms==$lookup.original_forms and $probe.effective_forms==$lookup.forms and
      $probe.reordered==$reverse and $lookup.forms==expected_forms($lookup.original_forms;$reverse) and
      ($prior==null or $lookup.original_forms==$prior.original_forms);
      "row targets or one-decision order differ \($name)") |
  require(all($probe.placements[]; . as $p |
     $previous[($p|placement_key(.)|tojson)] as $old_row |
     $p.entry==[1,0,0,0,$p.entry[4]] and $p.history==$lookup.history and
     $p.tail==row_tail($symbols[-1];$lookup.ahead;"own") and $p.empty==$lookup.empty_read and
     $p.right==2 and $p.wrong==0 and $p.origin=="synthesized_native_token" and
     (if ($lookup.original_forms|index($p.form))==null then $p.status=="form_absent"
      elif $old_row!=null then $p.status==(if $old_row.present then "collision" else "installed" end)
      else ($p.status|IN("collision","installed")) end));
      "lookup-local row was relocated, appended, overwritten or misweighted \($name)") |
  (INDEX($installed[];placement_key(.)|tojson)) as $installed |
  require(all($lookup.rows[]; . as $row | (stocked_key|tojson) as $key |
    if $installed[$key]!=null then ($row|row_payload)==planted_payload($installed[$key])
    elif $previous[$key]!=null then ($row|row_payload)==($previous[$key]|row_payload)
    else true end); "native lookup did not receive the sealed local rows \($name)");

def verify_probe($d;$pass;$old;$policy;$name):
  $pass.home_span.release_index as $at | $pass.home_release_lookup as $lookup |
  $pass.post_home_probe as $probe |
  require(($at==null)==($probe==null) and ($at==null)==($lookup==null);
        "post-home probe recorded outside the single release \($name)") |
  if $at==null then .
  else
    history_symbols($pass.steps[:$at]) as $symbols |
    require($at==$pass.home_span.period_index+1 and $probe.index==$at and
      $probe.policy==$policy and $probe.mask==$lookup.state and $probe.job_anchor==job_anchor($pass) and
      $pass.home_span.events[-1].actual_source==$pass.home_span.period_source and
      $d.prompt[$pass.home_span.period_source]==16 and $pass.reply[$at-1]==16 and
      all($pass.steps[$at+1:][]; .raw==.proposal_raw and
         (if .form_index!=null then .form==$lookup.original_forms[.form_index] else true end));
      "probe involved another transition or persisted beyond its decision \($name)") |
    verify_positions($probe;$lookup;$old;$policy;$symbols;$name) |
    verify_native($d;$pass;$policy;$at;$name)
  end;
