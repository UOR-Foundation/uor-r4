# Compare the coefficient vector of score(A) minus score(B) under both questions.
# Each bank owns a disjoint range of slots. Equal keys cancel within that bank.
def option($f;$g):
  if $g.start == null then {keys:$f.no_read_keys,index:0}
  else [$f.candidates | to_entries[] | select(.value.start==$g.start and .value.end==$g.end)
    | {keys:.value.keys,index:(.key+1)}] | if length==1 then first else error("missing or repeated option") end end;
def contrast($f;$a;$b):
  option($f;$a) as $left | option($f;$b) as $right |
  {tie_prefers_a:($left.index<$right.index),coefficients:
    [range(0;16) as $bank | if $left.keys[$bank]==$right.keys[$bank] then null else [$left.keys[$bank],$right.keys[$bank]] end]};
INDEX(.case_id) as $features |
[$truth |group_by(.group)[] |
 if length!=2 then error("incomplete pair") else . end |
 .[0] as $a | .[1] as $b |
 if $a.swapped_case_id!=$b.case_id or $b.swapped_case_id!=$a.case_id then error("invalid pair") else . end |
 contrast($features[$a.case_id];$a;$b) as $ab |
 contrast($features[$b.case_id];$a;$b) as $bb |
 {a:$a.case_id,b:$b.case_id,same_preference:($ab==$bb),mixed:($a.start==null or $b.start==null)}] as $pairs |
 {pairs:($pairs|length),unresolvable:([$pairs[]|select(.same_preference)]|length),by_type:
 ($pairs|group_by(.mixed)|map({mixed:.[0].mixed,pairs:length,unresolvable:map(select(.same_preference))|length})),cases:[$pairs[]|select(.same_preference)|{a,b}]}
