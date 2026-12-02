include "physical";
include "addresses";

(.rows|map(.id)) as $ids |
([.rows[]|select(.reached)|.id]) as $ready |
need(($ids|length)==64 and ($ids|unique|length)==64; "expected 64 unique planned rows") |
reduce [[$blind[0],"blind"],[$spans[0],"spans"],[$first[0],"first-home"],[$pending[0],"pending"],
        [$rival[0],"rival"],[$opener[0],"opener-reference"],[$copy[0],"copy"]][] as [$p,$name] (.; packet($p;$ready;$name)) |
([$blind,$spans,$first,$pending,$rival,$opener,$copy] | map(.[0].rows|INDEX(.id))) as [$b,$s,$f,$p,$v,$o,$c] |
need(all(.rows[];
  . as $w | .id as $id |
  reference($b[$id];$s[$id];$f[$id];$p[$id]) |
  opener_reference($w;$v[$id];$o[$id]) |
  if $w.reached then
    .first_stop=="eos" and .first_reply[-1]==1 and
    (.first_prompt+.first_reply)==.prompt[:((.first_prompt|length)+(.first_reply|length))] and
    .copy==$c[$id].copy and .sources.job.turn==2 and .sources.home.turn==2 and
    $o[$id].decoy_opener_index>.sources.home.period and
    ([.sources.job.start,.sources.home.start,$o[$id].decoy_opener_index]|min)>=.user_ranges[1][0] and
    ([.sources.job.period,.sources.home.period,$o[$id].decoy_successor_index]|max)<.user_ranges[1][1] and
    $o[$id].decoy_opener_index==([.prompt|to_entries[]|select(.value==2997)|.key]|first) and
    ([.prompt[]|select(.==2997)]|length)==1
  else true end);
  "source map, authentic stock history or user decoy failed") |
(.rows | group_by(.pair)) as $pairs |
need(($pairs|length)==32 and all($pairs[]; sort_by(.pending) as [$three,$two] |
  length==2 and $two.pending=="stop" and $three.pending=="job" and
  ($two|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy})==
  ($three|{conditions,context,question,common_instruction,first_prompt,first_reply,first_stop,decoy}) and
  $two.instruction!=$three.instruction and
  (if $two.reached and $three.reached then
     $o[$two.id].decoy_successor_index as $last |
     $o[$three.id].decoy_successor_index==$last and
     $two.sources==$three.sources and $two.prompt[:$last+1]==$three.prompt[:$last+1] and
     $two.expected[:-1]==$three.expected[:$three.home_period+1] and
     $two.copy[:-1]==$three.copy[:$three.home_period+1] and
     $two.prompt!=$three.prompt
   else true end));
  "pair facts, stock history, source addresses or planned direction changed") |
{pairs:($pairs|length),rows:($ids|length),reached:($ready|length),
 directions:(.rows|group_by(.pending)|map({pending:.[0].pending,planned:length,reached:n(.reached)})),
 distinct_facts:(.rows|map(.conditions.fact)|unique|length),
 request_families:(.rows|map(.conditions.family)|unique),
 stock_exact:(.rows|map(select(.reached)|stock(.)|select(.literal_exact))|length)}
