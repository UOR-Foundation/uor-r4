def arms: ["stock","baseline"] + [["native","job","home"][] as $source |
  ["native","correct","swapped"][] | $source+"-"+.];

[.[]|select(.cohort=="spent-fresh")]|sort_by(.id) as $fresh |
($fresh | map(select(.first.exact and .completion=="stop"))[:16] | map(.pair=null)) as $stops |
[["fresh",$fresh],["regress",$regress],["stops",$stops]][] as [$c,$rows] |
arms[] as $arm |
$rows[] | .cohort=$c | .arm=$arm | if .completion=="continue" then .completion="home" else . end |
if $damaged and $c=="fresh" and $arm=="home-native" and .id==$fresh[0].id then
  .first.words[0][21] = 14
else . end
