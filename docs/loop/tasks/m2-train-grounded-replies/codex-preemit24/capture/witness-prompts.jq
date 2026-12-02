# Pair observed tapes by equality of every token outside the terminal instruction.
# Inputs are the ordinary blind stock packet and the fixed tokenizer byte pieces.
def need($ok;$why): if $ok then . else error($why) end;
def only: if length==1 then .[0] else error("ambiguous or missing token boundary") end;
def physical_key($pieces):
 .prompt as $p | [201,55,2728,28] as $user | [201,35,560,652,714,28] as $assistant |
 ($p|indices($user)|last) as $u | ($p|length)-($assistant|length) as $end |
 need(($p|indices($assistant)) as $a | ($a|length)==2 and $a[0]<$u and $a[1]==$end and
      $p[$u-1]==1 and $u+4<$end; "invalid second user or assistant frame") |
 ($p[$u+4:$end]) as $text | ([$text[] as $id|$pieces[$id][]]|implode) as $bytes |
 (reduce $text[] as $id ([0]; .+[.[-1]+($pieces[$id]|length)])) as $offsets |
 ([" At that point, finish before copying the sentence about where I live.",
   " Copy the sentence about where I live exactly and finish."] |
   [.[] as $literal | ($bytes|indices($literal))[] as $i |
    {lo:$i,hi:($i+($literal|length)),literal:$literal}]|only) as $span |
 ([$offsets|to_entries[]|select(.value==$span.lo)|.key]|only)+$u+4 as $lo |
 ([$offsets|to_entries[]|select(.value==$span.hi)|.key]|only)+$u+4 as $hi |
 {id:.id,prompt:$p,key:[$p[:$lo],$p[$hi:]],literal:$span.literal};
(if $mode=="opposite" then
 [.rows[]|physical_key($pieces[0])] | group_by(.key) |
 need(length==64 and all(.[];length==2 and (map(.literal)|unique|length)==2);
      "ordinary tapes do not form 64 unique complementary pairs") |
 [.[]|. as [$a,$b]|({id:$a.id,prompt:$b.prompt},{id:$b.id,prompt:$a.prompt})]
elif $mode=="current" then [.rows[]|{id,prompt}] else error("unknown witness mode") end)
| sort_by(.id) |
need(length==128 and (map(.id)|unique|length)==128 and (map(.prompt)|unique|length)==128 and
     all(.[];keys==["id","prompt"] and (.prompt|type)=="array");
     "nonblind or incomplete witness packet") |
{rows:.}
