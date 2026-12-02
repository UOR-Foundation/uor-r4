($gold[0]|INDEX(.id)) as $g|($span[0]|INDEX(.id)) as $s|
map(. as $r|$g[.id] as $ref|select($ref.intent==$intent)|
 .baseline.passes[-1] as $p|(.prompt|length) as $pl|
 ([range(0;([$p.reply,$ref.gold]|map(length)|max)) as $i|select($p.reply[$i]!=$ref.gold[$i])|$i]|first) as $i|
 select($i!=null)|$p.steps[$i] as $d|$d.source as $src|
 {id,pair:$ref.pair,ending:$ref.ending,intent:$ref.intent,index:$i,expected:$ref.gold[$i],actual:$p.reply[$i],
  source:$src,action:$d.action,source_region:(if $src==null then "none" elif $src<$pl then "prompt"
   elif $src<$pl+($ref.job|length) then "generated first job sentence"
   elif $src<$pl+($ref.job|length)+($ref.home|length) then "generated second home sentence"
   else "other generated" end),
  valid_previous_sentences:($p.reply[:(($ref.job|length)+($ref.home|length))]==($ref.job+$ref.home)),
  entry:$s[.id].job_value_start})
