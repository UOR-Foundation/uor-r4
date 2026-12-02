def hist:group_by(.)|map({value:.[0],n:length});
def snapshot: [.terminal,.reply,[.steps[]|[.emitted,.source,.form,.entry,.incoming_cursor,.lookup_cursor]],.discarded,.unresolved_missed];
($base[0]|INDEX(.id)) as $b | ($refs[0]|INDEX(.id)) as $refs|
[.[] as $row|$b[$row.id] as $old|$refs[$row.id].order as $order|
 ($old.baseline.passes|map(.role_handoff.key_recovery.consumed_token!=null)|any) as $active|
 ($old.baseline.passes|map(snapshot)) as $x|($row.baseline.passes|map(snapshot)) as $y|
 {order:$order,active:$active,same:($x==$y),same_text:($x[-1][1]==$y[-1][1]),
  changed_onset:([range(0;([$x[-1][2],$y[-1][2]]|map(length)|max))as $i|
    select($x[-1][2][$i]!=$y[-1][2][$i])|$i][0])}]|
 [group_by([.order,.active])[]|{order:first.order,baseline_eligible:first.active,rows:length,
 step_tape_and_retry:(map(.same)|hist),returned_text:(map(.same_text)|hist),
 first_changed_step:(map(.changed_onset)|hist)}]
