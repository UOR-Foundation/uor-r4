# Build scoring controls by taking actual token/address tapes from the predecessor's
# synthetic fixture. No fixture or evaluator label is passed to a model.
map(select(.reference.order=="home_first" and .reference.mention_first=="home" and .reference.terminal_action=="stop"))|
sort_by(.reference.owed) as [$omit,$repeat]|
[("known","other","held-a","held-b") as $family|($omit,$repeat) as $row|
 $row.reference.owed as $owed|([$family,$owed]|join("-")) as $id|
 (if $family=="known" then $owed else null end) as $inferred|
 {ref:($row.reference+{id:$id,wording_group:($owed|tostring),repeat_pair:$family,repeat_wording:$family}),
 span:($row.spans+{id:$id}),arms:([("native","force-true","force-false") as $arm|
 (if $arm=="native" then $inferred==true else $arm=="force-true" end) as $effective|
 (if $effective then $repeat else $omit end).arms.perfect as $x|
 ($x.baseline.passes[0].steps|map(select(.emitted==16))) as $periods|($periods[1].index+1) as $index|
 (($x+{id:$id})|.baseline.passes[0].role_handoff.pending_action=(
 {bit:$inferred,inference:{bit:$inferred},opportunity:{index:$index,order:"home_first",first_period:($periods[0]|{index,source}),
 second_period:($periods[1]|{index,source}),branch:(if $effective then "saved_job" else "terminal" end)}}
 +(if $arm=="native" then {} else {intervention:{forced_bit:$effective,consumption:{index:$index,native_bit:$inferred,consumed_bit:$effective}}} end)
 )) as $raw|{key:$arm,value:$raw}]|from_entries)}]
