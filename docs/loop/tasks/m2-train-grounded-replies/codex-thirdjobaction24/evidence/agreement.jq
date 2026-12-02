# Reconcile two independently reconstructed tapes and two implementations of the EOS check.
def verified($s;$g;$act):
  if $s==null or $g==null then $s==null and $g==null
  else
    $s.emitted==$g.reply and $s.terminal==$g.terminal and
    $s.physical==$g.original_address_exact and $s.literal==$g.literal_exact and
    [$s.wrong.offset,$s.wrong.need,$s.wrong.got]==[$g.first_wrong_token.offset,$g.first_wrong_token.expected.id,$g.first_wrong_token.actual.id] and
    [$s.source_miss.offset,$s.source_miss.need,$s.source_miss.got]==
      [$g.first_wrong_source.offset,$g.first_wrong_source.expected_source,$g.first_wrong_source.actual_source] and
    $s.at==$g.boundary.offset and $s.auth_release==$g.boundary.third_release and
    [$s.boundary.id,$s.boundary.source]==[$g.boundary.actual.id,$g.boundary.actual_source] and
    $s.served_eos_at_target==$g.eos.at_required_offset and
    (if $act=="home" then
       $s.fourth.open_words==$g.copy.fourth_home.opening and
       $s.fourth.all_words==$g.copy.fourth_home.value and
       $s.fourth.all_source==$g.copy.fourth_home.physical_value and
       [$s.fourth.period.id,$s.fourth.period.source]==[$g.copy.fourth_home.period.actual.id,$g.copy.fourth_home.period.actual_source]
     else $g.copy.fourth_home==null end)
  end;
($registered[0]|INDEX(.id)) as $ref |
if (map(.id)|sort)!=($ref|keys) then error("different issued prompts "+$arm) else . end |
reduce .[] as $r ({arm:$arm,issued:length,agreed:0}; $ref[$r.id] as $row | $row.arms[$arm] as $g |
  if $r.action==$row.release_action and $r.reached==$row.reached and
     (($r.reached==false and $g==null) or ($r.reached and $g.attempts==$r.attempts and $g.retries==$r.retries and $g.steps==$r.steps and
       all(["first","returned"][];. as $s|verified($r[$s];$g[$s];$r.action))))
  then .agreed+=1 else error("independent token/address/EOS/attempt disagreement "+$arm+" "+$r.id) end)
