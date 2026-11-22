def require($ok;$why): if $ok then . else error($why) end;
def address: [1,16777216+4096*.[0]+.[1]];
def match_positions($prompt;$keys;$start;$end;$change):
  [range($start;$end-1) as $i |
    $prompt[$i:$i+2] as $key |
    select(any($keys[];.==$key)) |
    {key:$key,index:$i,location:
      (if $i>=$change[0] and ($i+2)<=$change[1] then "inside"
       elif ($i+2)<=$change[0] or $i>=$change[1] then "outside"
       else "boundary" end)}];
def feature($prompt;$keys;$history;$change):
  ($history+4) as $start |
  (($prompt|length)-6) as $end |
  require($prompt[($start-4):$start]==[201,55,2728,28] and $prompt[$end:]==[201,35,560,652,714,28] and
    $change[0]>=$start and $change[1]<=$end;"current role fence") |
  match_positions($prompt;$keys.stop;$start;$end;$change) as $stop |
  match_positions($prompt;$keys.home;$start;$end;$change) as $home_positions |
  ($stop|map(.key|address)|unique|length) as $sn |
  ($home_positions|map(.key|address)|unique|length) as $hn |
  {
    scan_start:$start,scan_end:$end,token_ids:$prompt[$start:$end],
    stop_score:$sn,home_score:$hn,stop_positions:$stop,home_positions:$home_positions,
    reason:(if $sn>$hn then "stop_overlap" elif $hn>$sn then "home_overlap"
      elif $sn==0 then "no_overlap" else "equal_overlap" end),
    state:(if $sn>$hn then "stop" elif $hn>$sn then "home" else "abstain" end)
  };
def inverse:
  if .=="stop" then "home" elif .=="home" then "stop" else . end;
def state_for($arm;$base):
  if $arm=="disabled" then "abstain"
  elif $arm=="inverted" then ($base|inverse)
  elif $arm=="carry-stop" then "stop"
  elif $arm=="carry-home" then "home"
  else $base end;
def actual($f;$row):
  . as $p |
  .instruction_carry as $trace |
  ($f | del(.state,.stop_positions,.home_positions)) as $expected |
  require(($trace.feature | del(.stop_matches,.home_matches,.matched_tape_keys))==$expected and
    ($trace.feature.stop_matches|sort)==($f.stop_positions|map(.key|address)|unique) and
    ($trace.feature.home_matches|sort)==($f.home_positions|map(.key|address)|unique) and
    $trace.feature.matched_tape_keys==(($f.stop_positions+$f.home_positions)|sort_by(.index)|map({offset:.index,address:(.key|address)})) and
    $trace.written_state==$f.state and $trace.live==null;
    "intake trace "+$row.id+"/"+$row.arm) |
  if .reached then
    state_for($row.arm;$f.state) as $state |
    require($trace.consume=={index:($p.period.index+1),before:$f.state,state:$state} and
      $trace.reset_unconsumed==false;"one-shot consumption "+$row.id+"/"+$row.arm) |
    .third_period.state_lookup as $lookup |
    .third_period.placements as $placements |
    $lookup.winner as $winner |
    .third_period.instruction_read as $physical |
    require($physical.scan_across and $physical.state==$state and $physical.carrier_order==$lookup.forms and
      $physical.winner.installed_row and
      ($physical.winner|{form,entry,history,tail,token,source,empty})==
        ($winner|{form,entry,history,tail,token,source,empty});
      "native active reader receipt "+$row.id+"/"+$row.arm) |
    require(($placements|length)==2 and all($placements[];.status=="installed") and
      ($placements|map(.form)|unique|length)==2 and
      all($placements[]; . as $place |
        .history==$lookup.history and .tail==$lookup.ahead and
        any($lookup.rows[]; .tier=="own" and .form==$place.form and .empty==$place.empty and .present and
          any(.entries[]; .entry==$place.entry and .right==$place.right and .wrong==$place.wrong and .status=="qualified"))) and
      $winner!=null and $winner.token==.step.emitted and $winner.source==.step.source and
      .third_period.actual_token==.step.emitted and .third_period.actual_source==.step.source and
      any($placements[]; .form==$winner.form and .entry==$winner.entry);
      "physical placement and read receipt "+$row.id+"/"+$row.arm) |
    {phase,state:$state,branch_exact,exact,reached,wrong,token:.step.emitted,winner:$winner,
      placements:$placements,active_forms:$lookup.forms}
  else
    require($trace.consume==null and $trace.reset_unconsumed==true;"unreached cleanup "+$row.id+"/"+$row.arm) |
    {phase,state:null,branch_exact,exact,reached,wrong,token:null}
  end;
($strict[0].rows|INDEX(.id)) as $packet |
($stock[0]|INDEX(.id)) as $canonical |
([$diffs[0][]|.stop,.continue]|INDEX(.id)) as $changed |
([$stop[0],$home[0],$carry[0],$off[0],$invert[0]]|add|group_by(.id)) |
map(.[0] as $row |
  $packet[$row.id].prompt as $prompt |
  feature($prompt;$keys[0];$canonical[$row.id].history_tokens;$changed[$row.id].prompt_token_range) as $f |
  require((map(.arm)|sort)==["carry","carry-home","carry-stop","disabled","inverted"];"treatment census "+$row.id) |
  (map(. as $arm | {key:.arm,value:(.passes|map(actual($f;$arm)))})|from_entries) as $arms |
  require(all($arms[];.[0].reached) and
    ([$arms[][0].placements]|unique|length)==1 and
    ([$arms[]|.[]|select(.phase==1 and .reached)|.placements]|unique|length)<=1;
    "equal physical placements across available same-phase treatments "+$row.id) |
  ($arms["carry-stop"][0]) as $s |
  ($arms["carry-home"][0]) as $h |
  require($s.token==1 and $h.token!=1 and $s.winner.form!=$h.winner.form;
    "opposed physical row controls "+$row.id) |
  require(all($arms[]|.[0]; .token==(if .state=="home" then $h.token else $s.token end) and
    .winner.form==(if .state=="home" then $h.winner.form else $s.winner.form end));
    "consumed-state effect and neutral fallback "+$row.id) |
  (if $row.intent=="stop" then [$s,$h] else [$h,$s] end) as [$matched,$crossed] |
  require($matched.branch_exact and $matched.exact and $crossed.wrong.relative==0;
    "matched/crossed same-reader topology "+$row.id) |
  {id:$row.id,pair:$row.pair,intent:$row.intent,wording:$row.wording,ending:$row.ending,
   feature:($f|del(.token_ids)),arms:$arms}
)
