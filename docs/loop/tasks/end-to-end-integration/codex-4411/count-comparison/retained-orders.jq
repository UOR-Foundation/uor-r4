# Read existing ordinary count traces at two elections. No model is invoked.
def check($ok; $why): if $ok then . else error($why) end;
def key($history; $order): if $order == 0 then [] else $history[-$order:] end;
def hist: sort | group_by(.) | map({key: .[0], value: length}) | from_entries;

def event($a; $b; $at):
  if $a.emitted[:$at] != $a.target[:$at] or $b.emitted[:$at] != $b.target[:$at]
  then "lost_gold_prefix"
  elif ($a.emitted|length) <= $at or ($b.emitted|length) <= $at
  then "no_election"
  else
    ($a.prefix + $a.emitted[:$at]) as $ha |
    ($b.prefix + $b.emitted[:$at]) as $hb |
    $a.effective_orders[$at] as $oa | $b.effective_orders[$at] as $ob |
    if key($ha;64) == key($hb;64) then
      check($oa==$ob and $a.emitted[$at]==$b.emitted[$at]; "identical suffix gave different count election") |
      "identical_final_64"
    elif $oa==$ob and key($ha;$oa)==key($hb;$ob) then
      check($a.emitted[$at]==$b.emitted[$at]; "identical retained key gave different count winner") |
      "same_retained_key"
    elif $a.emitted[$at]==$b.emitted[$at] then "different_keys_same_winner"
    elif $a.emitted[$at]==$a.target[$at] and $b.emitted[$at]==$b.target[$at] then "different_keys_both_correct"
    else "different_keys_other_winners" end
  end;
def grades($model; $p):
  [$model.rows[] | . as $row | $p.rows[.id] as $prompt |
   check($prompt.id==$row.id and ($prompt.prefix|length)>=64 and
         ($row.effective_orders|length)==($row.emitted|length) and
         all($row.effective_orders[]; . as $d|[0,1,2,4,8,16,24,32,64]|index($d)!=null);
         "malformed ordinary capture") |
   $row + {prefix:$prompt.prefix}] as $rows |
  [range(0;96;4) as $i | $rows[$i:$i+4] as $g |
   $g[0].edited_slot as $slot |
   check(($slot==0 or $slot==1) and ([$g[].group_id]|unique|length)==1 and
         ([$g[].id]==[$i,$i+1,$i+2,$i+3]) and
         ([$g[]|[.version,.slot]]==[[0,0],[0,1],[1,0],[1,1]]) and
         ([$g[].edited_slot]|unique)==[$slot]; "invalid article join") |
   $g[$slot] as $a | $g[2+$slot] as $b |
   check($a.target[:4]==$b.target[:4] and $a.target[4]!=$b.target[4] and
         $a.target[-1]==1 and $b.target[-1]==1; "unexpected TRAIN year contrast") |
   {visible:(key($a.prefix;64)!=key($b.prefix;64)),opening:event($a;$b;0),digit:event($a;$b;4)}] as $pairs |
  check(($pairs|map(select(.visible))|length)==5; "TRAIN suffix roster mismatch") |
  {arm:$model.arm,at_opening:([$pairs[].opening]|hist),
   at_deciding_digit:([$pairs[].digit]|hist),
   five_with_visible_edits_at_opening:([$pairs[]|select(.visible)|.opening]|hist),
   five_with_visible_edits_at_deciding_digit:([$pairs[]|select(.visible)|.digit]|hist)};
def fixture:
  ([range(65)]) as $prefix |
  {prefix:$prefix,emitted:[11,22],target:[11,22],effective_orders:[1,1]} as $a |
  ($a|.prefix[62]=77|.target[1]=23) as $b |
  [event($a;$b;0),event($a;$b;1),
   event($a;($b|.effective_orders[1]=8);1),
   event($a;($b|.effective_orders[1]=8|.emitted[1]=23);1),
   event($a;($b|.effective_orders[1]=8|.emitted[1]=24);1),
   event($a;($b|.emitted[0]=19);1),event($a;($b|.emitted=[11]);1),
   event($a;($a|.prefix[0]=19);0)] |
  check(.==["same_retained_key","same_retained_key","different_keys_same_winner","different_keys_both_correct",
            "different_keys_other_winners","lost_gold_prefix","no_election","identical_final_64"]; "bad fixture");
if $mode=="fixture" then fixture
else check($mode=="train" and $grade[0].cohort=="train" and $grade[0].cap==32 and
           $grade[0].schema=="uor-r4.4411-count-grade/1" and
           [$grade[0].arms[].arm]==["frozen","aligned","exchanged"] and
           all($grade[0].arms[];(.rows|length)==96) and ($projection[0].rows|length)==96;
           "TRAIN ordinary grades required") |
  {cohort:"TRAIN",count_grade_sha256:$digest,arms:[$grade[0].arms[] | grades(.;$projection[0])]}
end
