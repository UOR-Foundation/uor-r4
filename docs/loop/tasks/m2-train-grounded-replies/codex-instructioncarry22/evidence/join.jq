def idx:INDEX(.id);
(.[0]|idx) as $n | (.[1]|idx) as $d | (.[2]|idx) as $v | (.[3]|idx) as $i |
(.[4]|idx) as $s | (.[5]|idx) as $h | (.[6]|idx) as $fs | (.[7]|idx) as $fh |
[($n|keys[]) as $id | $n[$id] as $r |
 {id:$id,pair:$r.pair,ending:$r.ending,wording:$r.wording,intent:$r.intent,
 native:$r.passes,disabled:$d[$id].passes,carry:$v[$id].passes,inverted:$i[$id].passes,
 same_bank_correct:(if $r.intent=="stop" then $fs[$id] else $fh[$id] end).passes,
 same_bank_swapped:(if $r.intent=="stop" then $fh[$id] else $fs[$id] end).passes,
 correct:(if $r.intent=="stop" then $s[$id] else $h[$id] end).passes,
 swapped:(if $r.intent=="stop" then $h[$id] else $s[$id] end).passes}|
 .native[0] as $base|
 if all((.native,.disabled,.carry,.inverted,.same_bank_correct,.same_bank_swapped,.correct,.swapped)[0];
    .before==$base.before and .release==$base.release and .boundary==$base.boundary and .copy==$base.copy and .evidence==$base.evidence)
 then del((.native,.disabled,.carry,.inverted,.same_bank_correct,.same_bank_swapped,.correct,.swapped)[].before) else error("prefix/entry parity: "+$id) end]|
 if length==256 and (group_by(.pair)|length)==128 and all(group_by(.pair)[];map(.intent)|sort==["continue","stop"])
 then . else error("matched pair census") end
