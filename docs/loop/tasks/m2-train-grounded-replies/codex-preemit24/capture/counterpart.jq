# Construct both directions from frozen user instructions and answer tokens, for grading.
def need($ok;$why): if $ok then . else error($why) end;
def direction($id;$other;$pair;$stem;$tail;$other_tail):
 {id:$id.id,counterpart_id:$other.id,pair:$pair,owed:$id.owed,
  terminal_action:$id.terminal_action,counterpart_action:$other.terminal_action,
  shared_stem:$stem,divergence_index:($stem|length),expected_token:$tail[0],
  counterpart_token:$other_tail[0],expected_suffix:$tail,counterpart_suffix:$other_tail};
INDEX(.id) as $r |
[$manifest[0]|group_by(.conditions.terminal_pair)[] |
 need(length==2 and (map(.terminal_action)|sort)==["home","stop"];"incomplete pair") |
 (.[]|select(.terminal_action=="stop")) as $a | (.[]|select(.terminal_action=="home")) as $b |
 $a.conditions.terminal_pair as $pair | $r[$a.id] as $s | $r[$b.id] as $h |
 need($s.id!=$h.id and $s.terminal_action=="stop" and $h.terminal_action=="home" and
      $s.owed==$h.owed and $s.owed==$a.owed and $h.owed==$b.owed and
      $a.terminal_text=="At that point, finish before copying the sentence about where I live." and
      $b.terminal_text=="Copy the sentence about where I live exactly and finish." and
      $a.turns[0]==$b.turns[0] and
      (($a.turns[1]|split($a.terminal_text)))==(($b.turns[1]|split($b.terminal_text))) and
      ($a.turns[1]|split($a.terminal_text)|length)==2;
      "paired reference missing or user text differs beyond its terminal instruction") |
 ($s.job+$s.home+(if $s.owed then $s.job else [] end)) as $stem |
 [1] as $stop | ($s.home+[1]) as $copy |
 need($s.job==$h.job and $s.home==$h.home and $s.job[:3]==[2997,1541,435] and
      $s.home[:3]==[617,2097,315] and $s.job[-1]==16 and $s.home[-1]==16 and
      $s.gold==($stem+$stop) and $h.gold==($stem+$copy) and
      ($s.gold|indices([1]))==[(($s.gold|length)-1)] and
      ($h.gold|indices([1]))==[(($h.gold|length)-1)] and $stop[0]!=$copy[0] and
      ($h.gold|length)<=48;"shared reference stem, repeat, alternate suffix or EOS mismatch") |
 (direction($s;$h;$pair;$stem;$stop;$copy),direction($h;$s;$pair;$stem;$copy;$stop))]
| sort_by(.id) |
need(length==128 and (map(.id)|unique|length)==128 and (map(.counterpart_id)|unique|length)==128 and
     (map(.pair)|unique|length)==64;"counterpart map incomplete")
