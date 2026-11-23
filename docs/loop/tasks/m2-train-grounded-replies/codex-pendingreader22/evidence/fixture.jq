# Exercise correct, wrong and unknown readings on both polarities without executing the model.
[.[] as $x|("historical","novel") as $v|$x.ref as $q|
   ($q.id+"-"+$v) as $id|($q.owed) as $owed|
   (if $q.repeat_wording=="other" and $v=="novel" then ($owed|not)
    elif $q.repeat_wording=="held-a" and $v=="novel" then null else $owed end) as $bit|
   (if $bit==null then $x.arms.native elif $bit then $x.arms["force-true"] else $x.arms["force-false"] end) as $target|
   ($target|.baseline.passes[0].role_handoff.pending_action|=(
     del(.intervention)+{reader_inference:{status:"fixture",bit:$bit,consumption:{consumed_bit:$bit,index:.opportunity.index}}})) as $reader|
   {reference:($q+{id:$id,variant:$v,variant_pair:$q.id,repeat_pair:($q.repeat_pair+"-"+$v)}),span:($x.span+{id:$id}),
    arms:({ "slot-bind":$x.arms.native,"pending-reader":$reader,"pending-force-true":$x.arms["force-true"],"pending-force-false":$x.arms["force-false"]}
          |with_entries(.value.id=$id))}]
