# Enumerate each frozen phrase independently. This preserves overlapping matches
# from different phrases as well as repeated instances of one phrase.
def phrases: [
 ["opening","opening"],["introduction","opening"],["opening section","opening"],["first section","opening"],["initial section","opening"],
 ["exactly","exactly"],["only","exactly"],["alone","exactly"],["equal to","exactly"],["equal in length to","exactly"],
 ["at least","at_least"],["no fewer than","at_least"],["no shorter than","at_least"],["no less than","at_least"]
];
def lexical_candidates($text):
 [phrases[] as [$s,$v] | ($s|split(" ")|join("[[:space:]]+")) as $pat |
  $text|match("(?<![a-z0-9'])"+$pat+"(?![a-z0-9'])";"ig")|
  {lo:.offset,hi:(.offset+.length),value:$v,text:.string}]|sort_by([.lo,.hi,.value]);
def enumerate($prompt;$scope;$pieces):
 ($scope.byte_start-$scope.byte_first_in_token) as $base |
 (reduce range($scope.token_start;$scope.token_end) as $i
   ({offset:$base,tokens:[],bytes:[]}; ($pieces[$prompt[$i]]) as $bytes |
    if ($bytes|length)==0 then error("missing token piece") else . end |
    .tokens += [{i:$i,lo:.offset,hi:(.offset+($bytes|length))}]|
    .bytes += $bytes | .offset+=($bytes|length))) as $tape |
 ($tape.bytes[($scope.byte_start-$base):($scope.byte_end-$base)]) as $bytes|
 if any($bytes[];.>127) then error("non-ASCII evaluation qualifier") else . end |
 ($bytes|implode) as $text |
 {text:$text,candidates:(lexical_candidates($text)|map(. as $f|
   ($scope.byte_start+.lo) as $lo|($scope.byte_start+.hi) as $hi|
   [$tape.tokens[]|select(.lo<$hi and $lo<.hi)] as $tokens |
   {value:$f.value,span:{byte_start:$lo,byte_end:$hi,byte_first_in_token:($lo-$tokens[0].lo),
    byte_end_in_last_token:($hi-$tokens[-1].lo),token_start:$tokens[0].i,token_end:($tokens[-1].i+1),
    token_ids:$prompt[$tokens[0].i:($tokens[-1].i+1)]}}))};
