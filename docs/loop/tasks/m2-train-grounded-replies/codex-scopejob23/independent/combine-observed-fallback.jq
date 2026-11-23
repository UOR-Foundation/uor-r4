def checked($ok; $why; $id):
  if $ok then . else error($why + ": " + $id) end;
def exact: .exact_physical;
def word: if . then "force_true" else "force_false" end;
["baseline","scope","job","both","force_true","force_false","slot_bind"] as $names |
($packet[0].cases | INDEX(.id)) as $rows |
map(INDEX(.id)) as $raw |
checked(($raw|length)==($names|length) and all($raw[]; keys==($rows|keys)); "case census"; "all") |
[$rows[] as $row |
 $row.id as $id |
 ([range(0; ($names|length)) | {key:$names[.],value:$raw[.][$id].arms}] | from_entries) as $arms |
 checked(([$raw[] | .[$id].route] | unique | length)==1; "changed form route"; $id) |
 checked(all(range(0;([$arms[]|length]|min)); . as $phase |
     ([$arms[]|.[$phase].prefix] | unique | length)==1 and
     ([$arms[]|.[$phase].pending.inference] | unique | length)==1);
   "pre-intervention raw steps, opening, terminal state, native inference or physical gate differ"; $id) |
 checked(all(range(0;([$arms.force_true,$arms.force_false]|map(length)|min)); . as $phase |
   $arms.force_true[$phase] as $t | $arms.force_false[$phase] as $f |
   if $t.pending.opportunity == null then $f.pending.opportunity == null and $t.trajectory == $f.trajectory
   else $t.first_after_gate == 2997 and $f.first_after_gate != 2997
     and $t.pending.opportunity.branch != $f.pending.opportunity.branch end);
   "complementary switch controls do not produce distinct first emissions on the real gate"; $id) |
 ["baseline","scope","job","both"] as $readers |
 [$readers[] as $arm | range(0; ($arms[$arm] | length)) as $phase |
   $arms[$arm][$phase] as $p |
   $arms.baseline[$phase] as $b |
   $arms.slot_bind[$phase] as $slot |
   (if $p.selected != null then ($p.selected|word)
    elif $slot != null and $slot.selected == null then "slot_bind"
    elif $arm != "baseline" and $b != null and $b.selected == null then "baseline"
    else null end) as $policy |
   ($arms[$policy // "no_reference"][$phase]) as $q |
   {arm:$arm,phase:$phase,bit:$p.selected,legacy_bit:$slot.selected,reference:$policy,
    matches_reference:(if $q==null then null else $p.trajectory==$q.trajectory end),
    matches_old_assumption:(if $p.selected!=null or $slot==null then null else $p.trajectory==$slot.trajectory end),
    matches_force_true:($p.trajectory==$arms.force_true[$phase].trajectory),
    matches_force_false:($p.trajectory==$arms.force_false[$phase].trajectory),
    first_after:$p.first_after_gate,slot_after:$slot.first_after_gate
   }] as $controls |
 checked(all($controls[]; .matches_reference!=false);
   "reader full pass differs from a comparable policy at the same gate"; $id) |
 ($row.owed | word) as $correct | ($row.owed | not | word) as $swapped |
 $row | del(.prompt) | .controls=$controls |
 .arms = ($arms + {correct:$arms[$correct],swapped:$arms[$swapped]} |
    del(.slot_bind) | map_values(map(del(.trajectory,.prefix)))) ]
