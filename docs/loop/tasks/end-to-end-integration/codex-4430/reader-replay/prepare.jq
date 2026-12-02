# Input (-s): codex-4430/evidence/observations.jsonl. Output: one array per line (-c).
# The five ID fields are actor pair, wording, assignment swap, order reversal and queried side.
def values: [["arrow","balloon"],["rod","penny"],["kayak","nail"],
             ["camera","glove"],["cushion","folder"],["candle","magnet"]];
def grid: [range(8) as $p | range(2) as $a | range(2) as $r | range(2) as $s |
  "\($p)-0-\($a)-\($r)-\($s)"];
map(select(.event=="case" and .split=="dev" and (.id|split("-")[1])=="0")) |
sort_by(.id) |
if map(.id)!=grid or any(.[]; (.names|length)!=2 or (.names|unique|length)!=2)
then error("familiar DEV case grid or actor names invalid") else .[] end |
(.id|split("-")|map(tonumber)) as [$p,$form,$swap,$rev,$side] |
.names as $n | values[($p+3)%6] as $v |
[range(2) as $physical | (($physical+$rev)%2) as $k |
 "\($n[$k]) carried the \($v[($k+$swap)%2])."] + ["What did \($n[$side]) carry?"]
