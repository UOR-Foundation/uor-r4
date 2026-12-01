# Descriptive read of previously captured ordinary outputs. No teacher-forced prefix.
def require($ok; $message): if $ok then . else error($message) end;
def histogram: sort | group_by(.) | map({key: .[0], value: length}) | from_entries;
def first_difference($a; $b):
  first(range(0; ([($a|length), ($b|length)] | min)) as $i | select($a[$i] != $b[$i]) | $i);
def choice($row; $other; $index):
  if $row.emitted[:$index] != $row.target[:$index] then "lost_shared_prefix"
  elif ($row.emitted|length) <= $index then "ended_before_choice"
  elif $row.emitted[$index] == $row.target[$index] then "requested"
  elif $row.emitted[$index] == $other.target[$index] then "rival"
  else "third_id" end;
def pair($a; $b):
  first_difference($a.target; $b.target) as $i |
  require(($i|type)=="number" and $i<($b.target|length); "indistinguishable references") |
  {index:$i, a:choice($a;$b;$i), b:choice($b;$a;$i)};
def summarize:
  {pairs:length,
   both_requested:map(select(.a=="requested" and .b=="requested"))|length,
   one_requested:map(select((.a=="requested") != (.b=="requested")))|length,
   both_rival:map(select(.a=="rival" and .b=="rival"))|length,
   lane_outcomes:map(.a,.b)|histogram,
   reference_first_difference_offset:map(.index|tostring)|histogram};
def join_rows:
  require(($truth|length)==1 and $truth[0].cohort=="train" and
          ($truth[0].rows|length)==96 and ($observed|length)==96; "incomplete TRAIN panel") |
  [range(96) as $i | $truth[0].rows[$i] as $t | $observed[$i] as $r |
   require($t.id==$i and $r.id==$i and $r.prefix_u16le_sha256==$t.prefix_u16le_sha256 and
           (($r.emitted|length)>0) and ($t.target[-1]==1); "bad prefix or row") |
   $t + {emitted:$r.emitted}];
join_rows as $rows |
[range(0;96;4) as $i | $rows[$i:$i+4] as $g | $g[0].edited_slot as $changed |
 require(([$g[].group_id]|unique|length)==1 and
         [$g[]|[.version,.slot]]==[[0,0],[0,1],[1,0],[1,1]] and
         ([$g[].edited_slot]|unique)==[$changed] and ($changed==0 or $changed==1) and
         $g[1-$changed].target==$g[3-$changed].target and
         $g[0].target!=$g[1].target and $g[2].target!=$g[3].target and
         $g[$changed].target!=$g[$changed+2].target; "invalid article design") |
 {id:$g[0].group_id,
  questions:[pair($g[0];$g[1]),pair($g[2];$g[3])],
  edit:pair($g[$changed];$g[$changed+2]),
  unaffected_same:$g[1-$changed].emitted==$g[3-$changed].emitted}] as $groups |
require(([$groups[].id]|unique|length)==24; "repeated article") |
{question_changed_passage_fixed:([$groups[].questions[]]|summarize),
 fact_changed_question_fixed:([$groups[].edit]|summarize),
 unaffected_answer_emission_identical:([$groups[]|select(.unaffected_same)]|length),
 correct_first_id_by_id:([$rows[]|select(.emitted[0]==.target[0])|.emitted[0]|tostring]|histogram)}
