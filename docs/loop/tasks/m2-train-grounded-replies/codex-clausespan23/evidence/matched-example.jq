($manifest[0]|INDEX(.id)) as $m | map(INDEX(.id)) as $arms |
[$arms[0][]|select(.pair=="a0-now-home_first-held_a-true-plain_familiar-home")|.id as $id |
 {id:$id,pair,location,instruction:$m[$id].repeat_instruction,neutral_sentence:$m[$id].neutral_clause,
  arms:(["native","correct","neutral"] as $names | [range(0;3) as $i|$arms[$i][$id]|
    {key:$names[$i],value:{address:[.clause[0],(.clause[-1]+1)],consumed:.read,gate,expected,actual,wrong,exact}}]|from_entries)}]
