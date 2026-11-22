def view: {retry,first:.passes[0],returned:.passes[-1]};
($block[0]|INDEX(.id)) as $b | ($assistant[0]|INDEX(.id)) as $a |
map(. as $n | $b[.id] as $r | $a[.id] as $s |
 if $r.gold!=$n.gold or $n.gold!=$s.gold then error("unaligned references") else
 {id,pair,ending,intent,wording,prompt_length,ending_address,gold,native:($n|view),block:($r|view),assistant:($s|view)} end)
