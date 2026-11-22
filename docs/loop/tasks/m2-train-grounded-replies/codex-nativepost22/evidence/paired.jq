def byid: INDEX(.id);
(.[0]|byid) as $n|(.[1]|byid) as $o|(.[2]|byid) as $s|(.[3]|byid) as $c|
[($n|keys[]) as $id|$n[$id] as $r|
 {id:$id,pair:$r.pair,ending:$r.ending,intent:$r.intent,wording:$r.wording,question:$r.question,
  native:$r.passes,ordinary:$o[$id].passes,
  correct:(if $r.intent=="stop" then $s[$id].passes else $c[$id].passes end),
  swapped:(if $r.intent=="stop" then $c[$id].passes else $s[$id].passes end)}|
 .correct[0] as $ref|
 if all((.native,.ordinary,.correct,.swapped)[0];.boundary==$ref.boundary and .before==$ref.before and .release==$ref.release)
 then del((.native,.ordinary,.correct,.swapped)[].before) else error("physical pre-lookup divergence on "+$id) end]|
 if length==256 and (group_by(.pair)|length)==128 and all(group_by(.pair)[];map(.intent)|sort==["continue","stop"]) then . else error("census") end
