# Every native proposal, chosen source, emitted token, carry trace and form lookup in
# the initial pass is invariant to the retry verdict. Compare complete output on controls.
def trajectory:
 {reply,steps,terminal,missed,empty_read,empty_row_events,home_entry,home_span,home_release_lookup,form_lookup,job_carry};
def event_identity: map(del(.resolution,.certificate));
($off[0]|INDEX(.id)) as $base |
[.[] as $row| $base[$row.id] as $old |
 $row.baseline.passes[0] as $a | $old.baseline.passes[0] as $b |
 if $old.id==null or $old.prompt!=$row.prompt or ($a|trajectory)!=($b|trajectory)
    or ($a.miss_events|event_identity)!=($b.miss_events|event_identity) then error("native first-pass drift "+$row.id) else . end |
 [range(0;($a.miss_events|length)) as $i|$a.miss_events[$i] as $m|$b.miss_events[$i] as $o|select($m.resolution!=$o.resolution)|
   if $policy!="verified" or $b.job_carry==null or $m.index!=$b.job_carry.anchor_index+3 or $m.form!=1223 or $m.entry!=[2,7,4,0,268] or $m.dependency.failure!="no_bound_stand" or $o.resolution!="unresolved" then error("non-target miss changed") else . end|$m.index] as $changed |
 ($row.baseline.reply==$old.baseline.reply and $row.baseline.steps==$old.baseline.steps) as $same |
 if (($changed|length)==0 and ($same|not)) or ($changed|length)>1 then error("unexpected returned trajectory") else . end |
 {id:$row.id,changed:($changed|length),same_returned:$same,passes:($row.baseline.passes|length),initial_steps:($a.steps|length)}] |
 {policy:$policy,n:length,identical_first_passes:length,first_steps:(map(.initial_steps)|add),changed_miss_decisions:(map(.changed)|add),
  different_retained_trajectories:(map(select(.same_returned|not))|length),pass_counts:(group_by(.passes)|map([.[0].passes,length]))}
