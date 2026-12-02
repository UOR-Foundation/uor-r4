def samepath($b):
 .boundary==$b.boundary and .release==$b.release and .before==$b.before and
 .copy==$b.copy and .evidence==$b.evidence and .vote.placements==$b.vote.placements;
def samebank($b):
 (.vote|[.clause,.stop,.home,.stop_keys,.home_keys])==($b.vote|[.clause,.stop,.home,.stop_keys,.home_keys]);
map(INDEX(.id)) as $sets |
if ([$sets[]|keys]|unique|length)!=1 then error("case census") else . end |
[$sets[0]|keys[] as $id|.[$id] as $r|
 {id:$id,pair:$r.pair,ending:$r.ending,wording:$r.wording,intent:$r.intent,arms:{
 clause:$r.passes,unsigned:$sets[1][$id].passes,global:$sets[2][$id].passes,bound:$sets[3][$id].passes,disabled:$sets[4][$id].passes,
 correct:($sets[if $r.intent=="stop" then 5 else 6 end][$id].passes),
 swapped:($sets[if $r.intent=="stop" then 6 else 5 end][$id].passes)}}|
 .arms.clause[0] as $b|
 if all(.arms[][0];samepath($b)) and all((.arms.unsigned,.arms.global,.arms.bound)[0];samebank($b))
 then del(.arms[][].before) else error("changed preperiod tape, placements or lexical comparator: "+$id) end]|
 if all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("pair census") end
