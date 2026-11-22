# Added trace keys do not change predecessor state. Require every old field,
# including each ordered array item, to survive byte-for-byte in the baseline.
def includes_old($old):
  . as $new |
  if $new==$old then true
  elif ($old|type)=="object" and ($new|type)=="object" then
    all($old|keys[]; . as $k | ($new|has($k)) and ($new[$k]|includes_old($old[$k])))
  elif ($old|type)=="array" and ($new|type)=="array" and ($old|length)==($new|length) then
    all(range(0;$old|length); . as $i | $new[$i]|includes_old($old[$i]))
  else false end;
($prev[0]|INDEX(.id)) as $by |
if length!=$count or (map(.id)|unique|length)!=$count or ($by|length)!=$count then error("incomplete parity inputs") else . end |
map(. as $b | $by[$b.id] as $old |
 if ($old==null or (includes_old($old)|not)) then error("predecessor mismatch: "+$b.id) else
 {id,passes:(.baseline.passes|length),matched:true} end)
