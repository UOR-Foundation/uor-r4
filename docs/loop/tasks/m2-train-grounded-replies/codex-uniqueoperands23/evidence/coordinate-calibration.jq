include "lexical";
# One complete piece for each space/word here. Both opening readings begin at
# the same token; the nested longer span has a different byte and token end.
[" opening"," section"," was"," exactly"," one"]|map(explode) as $pieces|
{token_start:0,token_end:5,token_ids:[0,1,2,3,4],byte_start:1,byte_end:32,byte_first_in_token:1} as $scope|
enumerate([0,1,2,3,4];$scope;$pieces) as $found|
($found.candidates|map([.span.token_start,.span.token_end,.value]))==[[0,1,"opening"],[0,2,"opening"],[3,4,"exactly"]]
 and ($found.candidates[0].span.byte_start==1 and $found.candidates[0].span.byte_end==8)
 and ($found.candidates[1].span.byte_start==1 and $found.candidates[1].span.byte_end==16)
