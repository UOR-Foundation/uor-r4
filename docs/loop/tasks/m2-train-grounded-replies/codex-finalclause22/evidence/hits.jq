($ann[0]|INDEX(.id)) as $labels|
map(. as $row|$labels[.id] as $a|.baseline.passes[0].instruction_carry.feature as $f|
 {id,pair:$a.pair,wording:$a.wording,intent:$a.intent,subgroup:$a.subgroup,negated_home_stop:$a.negated_home_stop,
 hits:[$f.matched_tape_keys[] as $h|{offset:$h.offset,ids:$row.prompt[$h.offset:($h.offset+2)],
    key:$h.address,vote:(if any($f.stop_matches[]; .==$h.address) then "stop" elif any($f.home_matches[]; .==$h.address) then "home" else error("unrecognized key") end),
    location:(if $h.offset+2<=$a.token_start then "before" elif $h.offset>=$a.token_end then "after"
     elif $h.offset>=$a.token_start and $h.offset+2<=$a.token_end then "in" else "boundary" end),
    on_negator:(if $a.negation_token_start!=null then $h.offset<$a.negation_token_end and $h.offset+2>$a.negation_token_start else false end)}]})
