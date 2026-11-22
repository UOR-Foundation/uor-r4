include "bank";
include "locator";
def assert($ok;$why): if $ok then . else error($why) end;
def compare_votes($f;$trace;$clause):
  ($trace.feature|del(.clause)|.stop_matches|sort)==$f.stop_matches and
  ($trace.feature|del(.clause)|.home_matches|sort)==$f.home_matches and
  ($trace.feature|del(.clause,.stop_matches,.home_matches))==
    ($f|del(.state,.stop_matches,.home_matches)) and
  ($trace.feature.clause==$clause) and $trace.written_state==$f.state;
def consumption($arm;$state):
  if $arm=="disabled" then "abstain"
  elif $arm=="carry-stop" then "stop"
  elif $arm=="carry-home" then "home"
  else $state end;
def read($arm;$v;$locator;$original;$home_token):
  . as $p |
  .instruction_carry as $trace |
  assert(compare_votes($v;$trace;$locator) and $trace.live==null;"role-fenced packed vote parity") |
  if .reached then
    consumption($arm;$v.state) as $state |
    (.third_period|{original_lookup,original_source,original_token}) as $before |
    .third_period.state_lookup as $lookup |
    .third_period.placements as $placed |
    .third_period.instruction_read as $physical |
    $lookup.winner as $winner |
    assert($trace.consume=={index:($p.period.index+1),before:$v.state,state:$state} and
      $trace.reset_unconsumed==false and $p.period.source!=null;
      "write then consume once at source-period successor") |
    assert($before.original_lookup!=null and
      ($original==null or $before==($original.third_period|{original_lookup,original_source,original_token})) and
      [$lookup.index,$lookup.incoming_cursor,$lookup.lookup_cursor]==[($p.period.index+1),$p.period.source,$p.period.source] and
      ($lookup|{history,ahead,empty_read,reads,missed_before,missed_after_forms,original_forms})==
        ($before.original_lookup|{history,ahead,empty_read,reads,missed_before,missed_after_forms,original_forms});
      "pre-treatment reader and successor coordinates") |
    assert(($placed|length)==2 and
      ($placed|map(.form)|unique|length)==2 and
      ($placed|map(.entry[-1])|sort)==([1,$home_token]|sort) and
      all($placed[]; . as $entry |
        [.status,.right,.wrong,.history,.tail,.empty]==["installed",2,0,$lookup.history,$lookup.ahead,$lookup.empty_read] and
        any($lookup.rows[]; .tier=="own" and .stage=="answer" and .form==$entry.form and .present and
          [.history,.tail,.empty]==[$entry.history,$entry.tail,$entry.empty] and
          any(.entries[]; [.entry,.right,.wrong,.status,.source]==[$entry.entry,2,0,"qualified",null])));
      "two physically examined, equally supported entries in the live reader") |
    assert($physical.scan_across and $physical.state==$state and $physical.carrier_order==$lookup.forms and
      $physical.winner.installed_row and
      ($physical.winner|{form,entry,history,tail,token,source,empty})==
        ($winner|{form,entry,history,tail,token,source,empty}) and
      $winner.source==null and $winner.token==(if $state=="home" then $home_token else 1 end) and
      [$winner.token,$winner.source]==[.step.emitted,.step.source] and
      [$winner.token,$winner.source]==[.third_period.actual_token,.third_period.actual_source] and
      $physical.fourth_restore_winner==($state=="home") and
      .fourth_home.gate.status==(if $state=="home" then "entered" else "control_row_did_not_win" end) and any($placed[]; .form==$winner.form and .entry==$winner.entry);
      "actual carrier winner, emitted token, and inherited fourth gate") |
    {phase,state:$state,written_state:$v.state,branch_exact,exact,reached,wrong,token:.step.emitted,winner:$winner,
     placements:$placed,active_forms:$lookup.forms}
  else
    assert($trace.consume==null and $trace.reset_unconsumed==true;"unreached carry discarded") |
    {phase,state:null,written_state:$v.state,branch_exact,exact,reached,wrong,token:null}
  end;
def contains($outer;$span):
  ($outer!=null and $outer[0]!=null and $span!=null and $outer[0]<=$span[0] and $outer[1]>=$span[1]);
def covered($span;$offsets;$chunks;$start):
  [foreach range(0;($chunks|length)) as $i (
    0;
    .+($chunks[$i]|length);
    select(.-($chunks[$i]|length)<($span[1]+1) and .>($span[0]+1)) |
    $start+$i
  )] as $addresses |
  ($addresses|length)>0 and (($addresses-$offsets)|length)==0;
def coverage($selected;$label;$pieces;$start):
  ([$selected.byte_start,$selected.byte_end] | map(if .==null then null else .-1 end)) as $range |
  [$label.token_start,$label.token_end] as $annotated_tokens |
  ($label.clause_text|[match("\\bhome\\b";"gi") |
    [(.offset+$label.clause_byte_range[0]),(.offset+.length+$label.clause_byte_range[0])]]) as $home |
  {status:$selected.status,byte_range:$range,token_offsets:$selected.token_offsets,
   annotated_range:$label.clause_byte_range,annotated_token_range:$annotated_tokens,
   range_exact:($range==$label.clause_byte_range),
   token_range_exact:($selected.token_offsets==[range($annotated_tokens[0];$annotated_tokens[1])]),
   negation_in_clause:$label.negation_in_clause,
   negation_retained:(if $label.negation_byte_range==null then null
     else contains($range;$label.negation_byte_range) and
       ([range($label.negation_token_start;$label.negation_token_end)]-$selected.token_offsets|length)==0 end),
   home_retained:(if ($home|length)==0 then null else all($home[];contains($range;.) and covered(.;$selected.token_offsets;$pieces;$start)) end)};
($strict[0].rows|INDEX(.id)) as $packet |
($stock[0]|INDEX(.id)) as $tape |
($refs[0]|INDEX(.id)) as $ref |
($annotations[0]|INDEX(.id)) as $ann |
(add|group_by(.id)) |
map(.[0] as $row |
  $packet[$row.id].prompt as $prompt |
  $ann[$row.id] as $label |
  ($tape[$row.id].history_tokens+4) as $start |
  (($prompt|length)-6) as $end |
  assert((map(.arm)|sort)==["carry","carry-home","carry-stop","clause","disabled"] and
    $prompt[($start-4):$start]==[201,55,2728,28] and $prompt[$end:]==[201,35,560,652,714,28] and
    $label!=null;"arm, role fence and annotation census "+$row.id) |
  [$prompt[$start:$end][] | $pieces[0][.]] as $user_pieces |
  locate($user_pieces;$start;$end) as $locator |
  votes($prompt;$locator.token_offsets;$keys[0]) as $clause |
  votes($prompt;[range($start;$end)];$keys[0]) as $whole |
  (map(select(.arm=="carry"))|first|.passes) as $same |
  (map(. as $arm | {key:.arm,value:(.passes|map(
    . as $p |
    assert((.has_same_phase_control|not) or .prefix_parity;"changed pre-lookup steps or either miss evidence "+$row.id) |
    ($same|map(select(.phase==$p.phase))|first) as $original |
    if $arm.arm=="clause" then read($arm.arm;$clause;$locator;$original;$ref[$row.id].home[0])
    else read($arm.arm;$whole;null;$original;$ref[$row.id].home[0]) end))})|from_entries) as $arms |
  assert(all($arms[];.[0].reached) and
    ([$arms[][0].placements]|unique|length)==1 and
    ([$arms[]|.[]|select(.phase==1 and .reached)|.placements]|unique|length)<=1;
    "same entries across all same-phase treatments "+$row.id) |
  (if $row.intent=="stop" then [$arms["carry-stop"],$arms["carry-home"]]
   else [$arms["carry-home"],$arms["carry-stop"]] end) as [$matched,$crossed] |
  assert(all($matched[];.branch_exact and .exact) and all($crossed[];.wrong.relative==0);
    "matched and crossed exact topology "+$row.id) |
  {id:$row.id,pair:$row.pair,intent:$row.intent,wording:$row.wording,ending:$row.ending,
   subgroup:$label.subgroup,locator:coverage($locator;$label;$user_pieces;$start),whole_votes:$whole,clause_votes:$clause,arms:$arms}
)
