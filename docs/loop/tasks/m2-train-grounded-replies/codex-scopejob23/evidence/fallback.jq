# Supplemental characterization of initial SlotBind fallback check; preserve its disagreements.
def hist:group_by(.)|map({value:.[0],n:length});
. as [$slot,$old,$reader,$yes,$no]|
[$reader|keys[] as $id|.[$id].attempts[] as $p|
 ($slot[$id].attempts|map(select(.lane==$p.lane))|first) as $l|
 ($old[$id].attempts|map(select(.lane==$p.lane))|first) as $b|
 ($yes[$id].attempts|map(select(.lane==$p.lane))|first) as $t|
 ($no[$id].attempts|map(select(.lane==$p.lane))|first) as $f|
 {id:$id,bit:$p.reader.bit,baseline_bit:$b.reader.bit,slot_bit:$l.native,
 same_prefix:($p.prefix==$b.prefix and $p.prefix==$l.prefix),same_gate:($p.opportunity==$b.opportunity and $p.opportunity==$l.opportunity),
 same_baseline:($p.full_steps==$b.full_steps),same_slotbind:($p.full_steps==$l.full_steps),
 same_true:($p.full_steps==$t.full_steps),same_false:($p.full_steps==$f.full_steps),
 branch:$p.branch,slot_branch:$l.branch,first_token:$p.first_after,slot_token:$l.first_after}] as $rows|
 {total:($rows|length),prefix_gate_mismatches:[$rows[]|select((.same_prefix and .same_gate)|not)],
 recognized_mismatches:[$rows[]|select(.bit!=null and (if .bit then .same_true else .same_false end|not))],
 abstained:($rows|map(select(.bit==null))|length),
 abstained_vs_baseline:($rows|map(select(.bit==null)|[.baseline_bit,.same_baseline])|hist),
 abstained_vs_slotbind:($rows|map(select(.bit==null)|[.slot_bit,.same_slotbind,.branch,.slot_branch])|hist),
 mismatch_details:($rows|map(select(.bit==null and (.same_slotbind|not))|[.slot_bit,.branch,.slot_branch,.first_token,.slot_token,.same_true,.same_false])|hist),
 example:($rows|map(select(.bit==null and (.same_slotbind|not)))|first)}
