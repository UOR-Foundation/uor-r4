def absent: 4294967295;
def check($ok; $reason): if $ok then . else error($reason) end;
def observed($row):
  if $row.routing.admission==null then null
  else $row.routing.admission|{target,distance} + {slot:$row.routing.admission_slot} end;
def predicted($score):
  if $score.d0==$score.d1 then null
  elif $score.d0<$score.d1 then {target:0,distance:$score.d0,slot:$score.s0}
  else {target:1,distance:$score.d1,slot:$score.s1} end;
(INDEX($ledger[];.id)) as $rows |
(INDEX($device[];.row)) as $scores |
(INDEX($reference[0][];.id)) as $refs |
check(($rows|length)==4096 and ($scores|length)==4096 and ($refs|length)==512 and ($grade[0]|length)==512;
  "unexpected held-admission enrollment") |
[$grade[0][] | . as $r | $rows[$r.id] as $ordinal | $refs[$r.id] as $ref | $scores[$ordinal.row|tostring] as $score |
  check($ref!=null and $ordinal!=null and $score!=null and $ordinal.fold==$ref.family_id and
    $ordinal.placement==$ref.placement and $ordinal.fold==$score.fold; "misaligned ordinary admission: " + $r.id) |
  predicted($score) as $expected |
  check(($expected.target // absent)==$score.target; "device-selected target disagrees with distance") |
  {id:$r.id,fold:$ordinal.fold,placement:$ref.placement_name,wrapper:$ref.wrapper,expected_label:$ref.admission,
   reached:$r.reached,device:$score,expected:$expected,observed:observed($r),
   classification:(if ($r.reached|not) then "unissued" elif [$score.d0,$score.d1]==[absent,absent] then "no_support"
      elif $expected==null then "tie" elif $expected.target==0 then "defer" else "take" end),
   matched:($r.reached and observed($r)==$expected)}] as $checks |
{enrolled:($checks|length),reached:([$checks[]|select(.reached)]|length),matched:([$checks[]|select(.matched)]|length),
  by_placement:($checks|group_by([.placement,.wrapper,.expected_label,.classification])|map(
    {placement:.[0].placement,wrapper:.[0].wrapper,expected_label:.[0].expected_label,classification:.[0].classification,rows:length})),
  mismatches:[$checks[]|select(.reached and (.matched|not))],rows:$checks}
