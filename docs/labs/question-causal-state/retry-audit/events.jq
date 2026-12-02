include "common";

def history_symbols($steps):
  reduce $steps[] as $s ({symbols:[],last:null};
    if $s.source==null then .symbols+=[$s.emitted]
    elif .symbols[-1]!=4096 or .last==null or .last+1!=$s.source then .symbols+=[4096]
    else . end | .last=$s.source) | .symbols[-16:];
def history_word($symbols):
  reduce $symbols[] as $symbol ([0,0,0,1];
    [.[0]*8192, .[1]*8192, .[2]*8192, .[3]*8192+$symbol] as $words |
    [range(0;4) as $i | (($words[$i]%4294967296) +
       (if $i==3 then 0 else ($words[$i+1]/4294967296|floor) end))]);
def row_history($symbols;$tier):
  if $tier=="tail" then [0,0,0,0,0,0,0,0]
  else history_word($symbols[:8]) + history_word($symbols[8:]) end;
def row_tail($symbol;$ahead;$tier):
  if $tier=="shared" then 4294967294
  elif $symbol==4096 then $ahead // 4294967294 else 4294967295 end;
def pointer_read($context;$d):
  $d.anchor as $anchor |
  ($d.floor+(if $d.wide then 1 else 0 end)) as $low |
  if $anchor==null then {source:null,failure:"anchor_before_prompt"}
  elif $anchor<$low then {source:null,failure:"anchor_outside_window"}
  elif $d.reach==0 then {source:$anchor,failure:null}
  else
    [$low | range(.;$anchor) | select(
        $context[.]==$d.anchor_token and
        (($d.wide|not) or $context[.-1]==$d.preceding_token)) |
      select(if $d.stand_by=="latest" then true
             elif $d.stand_by=="pair" then .+$d.reach<$anchor and $context[.+$d.reach-1]==$d.before
             else error("unsupported bind in frozen pointer evidence") end)][-1] as $stand |
    if $stand==null then {source:null,failure:
      (if $d.stand_by=="latest" then "no_native_stand" else "no_bound_stand" end)}
    elif $stand+$d.reach>=$anchor then {source:null,failure:"source_crosses_anchor"}
    elif $d.stand_by=="latest" and $d.before!=$context[$stand+$d.reach-1] then
      {source:null,failure:"predecessor_mismatch"}
    else {source:($stand+$d.reach),failure:null} end
  end;
def verify_dependency($context;$event;$start):
  $event.entry as $entry | $event.dependency as $d |
  ($context|length) as $end |
  require(($d.floor|is_u32) and $d.floor<$end;
       "invalid dependency window") |
  if $d.kind=="copy_pair" then
    require($entry==[4,0,0,0,0] and $d.target==$end and
          $d.pair==(if $end-$d.floor>=2 then $context[-2:] else null end) and
          ($d.pair==null or all(range($d.floor+1;$end-1);
            $context[.-1:.+1]!=$d.pair)); "failed pair has a live copy source")
  elif $d.kind=="pointer_stand" then
    (if $start>=$entry[1]+1 then $start-1-$entry[1] else null end) as $anchor |
    require($entry[0]==2 and $d.start==$start and $d.anchor==$anchor and
       $d.anchor_token==(if $anchor==null then null else $context[$anchor] end) and
       $d.preceding_token==(if $anchor==null or $anchor==0 then null else $context[$anchor-1] end) and
       $d.reach==$entry[2] and $d.wide==($entry[3]==1) and
       $d.before==(if $d.reach==0 then null else $entry[4] end) and
       pointer_read($context;$d)=={source:null,failure:$d.failure}; "failed pointer has a live source or mismatched coordinates")
  else error("unknown failed dependency") end;
def native_source($context;$start;$cursor;$floor;$by;$entry):
  if $entry[0]==2 then
    (if $start>$entry[1] then $start-1-$entry[1] else null end) as $anchor |
    pointer_read($context;{anchor:$anchor,anchor_token:
      (if $anchor==null then null else $context[$anchor] end), preceding_token:
      (if $anchor==null or $anchor==0 then null else $context[$anchor-1] end),
      floor:$floor,wide:($entry[3]==1),reach:$entry[2],before:$entry[4],stand_by:$by}).source
  elif $entry==[3,0,0,0,0] then
    if $cursor!=null and $cursor+1<$start then $cursor+1 else null end
  elif $entry==[4,0,0,0,0] then
    ($context|length) as $end |
    ([range($floor+1;$end-1) | select($context[.-1:.+1]==$context[-2:])][-1]) as $source |
    if $source==null then null else $source+1 end
  else null end;
def prove_resolution($input;$pass;$event;$step;$context;$cursor):
  $event.decision as $decision |
  $decision.witness as $w |
  $event.dependency.floor as $window |
  ($input.prompt|length) as $start |
  if $step==null then
    require($event.resolution=="unresolved";"exhaustion lost a miss")
  else
    ([$window | range(.;$start) | select($input.prompt[.]==1)][-1]) as $eos |
    (if $eos==null then $window else $eos+1 end) as $floor |
    (if $step.action=="entry_latch" then $input.job_entry_start
     elif $step.action=="continue" and $step.active_before!=null then $step.active_before+1
     else null end) as $copy |
    require($decision.current_turn_floor==$floor and $decision.expected_copy==$copy and
       (if $copy==null then true else
          $step.attempt_source==$copy and $step.source==$copy and $copy<$start and
          ($input.prompt[$copy]==$step.emitted) and (protocol_boundary($input.prompt;$copy)|not) and
          (if $step.action=="entry_latch" then $step.index==3 and $pass.reply[:3]==[2997,1541,435] and
              $step.active_before==null
           else $step.active_before==$pass.steps[$step.index-1].active_after end)
        end); "copy provenance or current question window differs") |
    require(if $w==null then true
       else ($w.origin|IN("selected_row","agreement")) and ($w.slot|is_u32) and ($w.rank|is_u32)
         and ($w.right|is_u32) and ($w.wrong|is_u32) and $w.right>=$w.minimum_right
         and ($w.minimum_right|IN(1,2)) and
         (if $w.origin=="agreement" then $w.minimum_right==2
          elif $pass.form_lookup!=null then
            $w.minimum_right==(if $pass.form_lookup.reads.explain then 1 else 2 end)
          else true end) and
         ($w.source|is_u32) and $w.source<($context|length) and
         $w.source==$step.stock_source and $w.token==$step.stock_token and
         $context[$w.source]==$w.token and
         $w.source==native_source($context;$start;$cursor;$window;($event.dependency.stand_by // "pair");$w.entry) and
         $w.history==$step.proposal_raw[6:14] and $w.tail==$step.proposal_raw[5] and
         $w.empty==($step.proposal_raw[4]==1) and
         (if $w.origin=="selected_row" then
            $w.form==$step.form and $w.form_index==$step.form_index and $step.kind<2
          else true end) end; "read witness does not resolve its recorded token and source") |
    (if $w==null or $event.entry[0]!=2 or $w.origin!="selected_row" or
        $w.right<2 or $w.entry==$event.entry or
        $step.source!=$w.source or $step.emitted!=$w.token or $w.source>=$start then "unresolved"
     elif $copy==$w.source and $step.attempt_source==$w.source then "combined_copy"
     elif $w.entry[0]==2 and $w.entry[2]==0 and $event.entry[2]>0 and
          $event.entry[1]!=$w.entry[1] and $w.source>=$floor and
          $w.source==$start-1-$w.entry[1] then "direct_anchor"
     else "unresolved" end) as $expected |
    require($event.resolution==$expected;"resolution differs from independent provenance rule")
  end;
def prove_event($input;$pass;$event;$name):
  ($event.index) as $i |
  ($input.prompt+$pass.reply[:$i]) as $context |
  ($pass.steps[$i]) as $step |
  (history_symbols($pass.steps[:$i])) as $symbols |
  (if $step==null then $pass.exhaustion.lookup_cursor else $step.lookup_cursor end) as $cursor |
  (if $cursor==null then null else $input.prompt[$cursor+1] end) as $ahead |
  $pass.form_lookup as $lookup |
  require(($i|is_u32) and $i<=($pass.steps|length)
     and ($step!=null or $pass.terminal=="exhausted")
     and ($event.tier|IN("own","tail","shared")) and ($event.form|is_u32) and
     ($event.form_index|is_u32) and ($event.slot|is_u32)
     and ($event.rank|is_u32) and ($event.right|is_u32) and $event.right>=2 and ($event.wrong|is_u32)
     and ($event.empty|type)=="boolean" and ($pass.empty_read or ($event.empty|not))
     and $event.history==row_history($symbols;$event.tier) and
     $event.tail==row_tail($symbols[-1];$ahead;$event.tier) and
     (if $event.tier=="own" then true else $symbols[-1]==4096 and $ahead!=null end) and
     (if $lookup!=null then
       $event.form==(if $i==$lookup.index then $lookup.forms else $lookup.original_forms end)[$event.form_index]
      elif $event.form_index==0 then $event.form==1223 else true end) and
     (if $step==null then $event.decision==null else
       ($event.decision|{proposal_raw,raw,incoming_cursor,lookup_cursor,active_before,attempt_source,action})==
       ($step|{proposal_raw,raw,incoming_cursor,lookup_cursor,active_before,attempt_source,action}) end);
     "miss event drifted from the native transition \($name)/\($i)") |
  verify_dependency($context;$event;($input.prompt|length)) |
  prove_resolution($input;$pass;$event;$step;$context;$cursor);
def audit_events($input;$pass;$name):
  ($pass.miss_events) as $events |
  require(($events|type)=="array" and $pass.missed==(($events|length)>0) and
      (if $pass.form_lookup==null then true else
          $pass.form_lookup.index as $release |
          $pass.form_lookup.missed_before==any($events[];.index<$release)
          and $pass.form_lookup.missed_after_forms==any($events[];.index<=$release)
       end) and
      $pass.unresolved_missed==any($events[];.resolution=="unresolved") and
      ([$events[].index]|sort)==[$events[].index] and
      ([$events[]|[.index,.tier,.form,.history,.tail,.empty]]|unique|length)==($events|length);
      "miss events or unresolved aggregate differ \($name)") |
  reduce $events[] as $event (.; prove_event($input;$pass;$event;$name));
