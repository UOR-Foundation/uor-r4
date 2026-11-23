# Build raw evaluator fixtures from the previous physical tapes. The decoder never sees these.
def reader($x;$value):
 (if $value==null then $x.arms.native elif $value then $x.arms["force-true"] else $x.arms["force-false"] end)|
 .baseline.passes[0].role_handoff.pending_action|=(del(.intervention)+{reader_inference:{status:"fixture",bit:$value,consumption:{index:.opportunity.index,consumed_bit:$value}}});
[.[] as $x|("plain","alternate") as $s|("familiar","alternate") as $j|
 $x.ref as $q|([$q.id,$s,$j]|join("-")) as $id|
 ($s=="plain") as $ps|($j=="familiar") as $fj|
 {ref:($q+{id:$id,scope_wording:$s,job_wording:$j,location:"late",factor_block:$q.id,
 repeat_pair:([$q.repeat_pair,$s,$j]|join("-")),scope_pair:([$q.id,$j]|join("-")),job_pair:([$q.id,$s]|join("-"))}),
 span:($x.span+{id:$id}),
 arms:({"slot-bind":$x.arms.native,"pending-force-true":$x.arms["force-true"],"pending-force-false":$x.arms["force-false"],
 "pending-reader":reader($x;if $ps and $fj then $q.owed else null end),
 "pending-scope":reader($x;if $fj then $q.owed else null end),
 "pending-job-ref":reader($x;if $ps then $q.owed else null end),
 "pending-scope-job":reader($x;$q.owed)}|with_entries(.value.id=$id))}]
