($reversed[0]|INDEX(.id)) as $r |
map(. as $x | $r[$x.id] as $y |
 if $y==null or $x.gold!=$y.gold or $x.ending!=$y.ending or $x.intent!=$y.intent then error("unmatched arms") else
 {id,pair,intent,wording,ending,gold,native:($x|{retry,first:.passes[0],returned:.passes[-1]}),
  reversed:($y|{retry,first:.passes[0],returned:.passes[-1]})} end)
