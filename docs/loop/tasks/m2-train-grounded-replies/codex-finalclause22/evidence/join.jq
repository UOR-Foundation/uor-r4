def indexarm: INDEX(.id);
def compare($x;$base):
  $x.boundary==$base.boundary and $x.release==$base.release and $x.before==$base.before and
  $x.copy==$base.copy and $x.evidence==$base.evidence and $x.vote.placements==$base.vote.placements;
(.[0]|indexarm) as $whole|(.[1]|indexarm) as $clause|(.[2]|indexarm) as $disabled|
(.[3]|indexarm) as $s|(.[4]|indexarm) as $h|($ann[0]|indexarm) as $labels|
[($whole|keys[]) as $id|$whole[$id] as $r|($labels[$id]//error("missing clause annotation")) as $g|
 {id:$id,pair:$r.pair,ending:$r.ending,wording:$r.wording,intent:$r.intent,annotation:$g,
  whole:$r.passes,clause:$clause[$id].passes,disabled:$disabled[$id].passes,
  correct:(if $r.intent=="stop" then $s[$id] else $h[$id] end).passes,
  swapped:(if $r.intent=="stop" then $h[$id] else $s[$id] end).passes}|
 .whole[0] as $base|
 if all((.whole,.clause,.disabled,.correct,.swapped)[0];compare(.;$base))
 then del((.whole,.clause,.disabled,.correct,.swapped)[].before)
 else error("prefix or row placement differs: "+$id) end]|
 if length==($ann[0]|length) and all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("pair census") end
