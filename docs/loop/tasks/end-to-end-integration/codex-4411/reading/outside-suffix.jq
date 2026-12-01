# Same-question fact edits, split by what the 64-ID suffix baseline can observe.
def need($condition; $message): if $condition then . else error($message) end;
def reply: {emitted,stop};
def exact: .emitted==.target and .stop=="eos";
def census:
  {pairs:length,
   different_emissions:map(select(.different))|length,
   changed_with_neither_reply_exact:map(select(.different and .nexact==0))|length,
   exactly_one_reply_exact:map(select(.nexact==1))|length,
   both_replies_exact:map(select(.nexact==2))|length,
   both_correct_through_distinguishing_id:map(select(.both_at_choice))|length,
   both_correct_through_distinguishing_id_reversed:map(select(.reversed_at_choice))|length,
   full_four_replies_exact:map(select(.all_four))|length};
need($t[0].cohort=="train" and ($t[0].rows|length)==96 and ($p[0].rows|length)==96 and
     ($a|length)==96;"incomplete TRAIN sources") |
[range(96) as $i | $t[0].rows[$i] as $label | $p[0].rows[$i] as $prompt | $a[$i] as $seen |
 need([$label.id,$prompt.id,$seen.id]==[$i,$i,$i] and ($prompt.prefix|length)>0 and
      $seen.prefix_u16le_sha256==$label.prefix_u16le_sha256 and $label.target[-1]==1 and
      ($seen.emitted|length)>0 and ($seen.stop=="eos" or $seen.stop=="cap") and
      (($seen.stop=="eos")==($seen.emitted[-1]==1)); "bad capture row") |
 $label+{suffix:$prompt.prefix[-64:],emitted:$seen.emitted,stop:$seen.stop}] as $rows |
[range(0;96;4) as $i | $rows[$i:$i+4] as $g | $g[0].edited_slot as $s |
 need(([$g[].group_id]|unique|length)==1 and [$g[]|[.version,.slot]]==[[0,0],[0,1],[1,0],[1,1]]
      and ([$g[].edited_slot]|unique)==[$s] and ($s==0 or $s==1); "bad article join") |
 $g[$s] as $x | $g[$s+2] as $y | $g[1-$s] as $u | $g[3-$s] as $v |
 need($u.target==$v.target and $x.target!=$y.target and $x.target!=$u.target and $y.target!=$v.target;
      "bad changed or unaffected target") |
 first(range(0; ([($x.target|length),($y.target|length)]|min)) as $k |
       select($x.target[$k]!=$y.target[$k]) | $k) as $k |
 {group:$x.group_id, invisible:($x.suffix==$y.suffix), different:(($x|reply)!=($y|reply)),
  nexact:([$x,$y]|map(select(exact))|length),all_four:all($g[];exact),
  both_at_choice:($x.emitted[:$k+1]==$x.target[:$k+1] and $y.emitted[:$k+1]==$y.target[:$k+1]),
  reversed_at_choice:($x.emitted[:$k+1]==$y.target[:$k+1] and $y.emitted[:$k+1]==$x.target[:$k+1]),
  unaffected_invisible:($u.suffix==$v.suffix),unaffected_different:(($u|reply)!=($v|reply)),
  unaffected_both_exact:(($u|exact) and ($v|exact))}] as $groups |
need(($groups|length)==24 and ([$groups[].group]|unique|length)==24; "missing article or choice") |
{arm:$arm,cohort:"TRAIN",checkpoint_sha256:$model,capture_sha256:$capture,
 changed_fact_same_terminal_64:($groups|map(select(.invisible))|census),
 changed_fact_different_terminal_64:($groups|map(select(.invisible|not))|census),
 unaffected_question_same_terminal_64:($groups|map(select(.unaffected_invisible))|
   {pairs:length,different_emissions:map(select(.unaffected_different))|length,
    both_replies_exact:map(select(.unaffected_both_exact))|length})}
