def pairs($tokens): [range(1;($tokens|length)) as $end | [$tokens[$end-1],$tokens[$end]]] | unique;
def require($ok;$why): if $ok then . else error($why) end;
($strict[0].rows | INDEX(.id)) as $packet |
require(length == 128 and (map(.pair_id)|unique|length)==128;"historical pair census") |
[.[] as $pair | ["stop","continue"][] as $intent |
  $pair[$intent] as $span | $packet[$span.id].prompt as $prompt |
  $span.prompt_token_range as [$a,$b] |
  ($pair.history_tokens+4) as $start |
  (($prompt|length)-6) as $end |
  require($a>=$start and $b<=$end and
    $prompt[($start-4):$start]==[201,55,2728,28] and
    $prompt[$end:]==[201,35,560,652,714,28] and
    $prompt[$a:$b]==$span.token_ids;"historical user/span binding "+$span.id) |
  {
    intent:$intent,
    current:pairs($span.token_ids),
    background:(pairs($prompt[$start:$a])+pairs($prompt[$b:$end]))
  }
] |
(map(select(.intent=="stop")|.current)|add|unique) as $stop |
(map(select(.intent=="continue")|.current)|add|unique) as $home |
(map(.background)|add|unique) as $background |
($stop-($home+$background)) as $want_stop |
($home-($stop+$background)) as $want_home |
require(($embedded[0].stop|sort)==$want_stop and ($embedded[0].home|sort)==$want_home;
  "compiled bank exact key-set equivalence") |
{historical_rows:length,stop_pair_count:($stop|length),continue_pair_count:($home|length),
 background_pair_count:($background|length),stop:$want_stop,home:$want_home}
