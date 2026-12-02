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
 checked(all(["baseline","scope","job","both"][]; . as $arm |
      all(range(0; ($arms[$arm] | length)); . as $phase |
        $arms[$arm][$phase] as $p |
        (if $p.selected == null then "slot_bind" else ($p.selected|word) end) as $policy |
        $arms[$policy][$phase] as $q |
        $q != null and $p.trajectory == $q.trajectory
        and ($p.pending.opportunity|del(.branch)) == ($q.pending.opportunity|del(.branch))));
   "reader full pass changed outside the consumed policy or abstention fallback"; $id) |
 ($row.owed | word) as $correct | ($row.owed | not | word) as $swapped |
 $row | del(.prompt) |
 .arms = ($arms + {correct:$arms[$correct],swapped:$arms[$swapped]} |
    del(.slot_bind) | map_values(map(del(.trajectory,.prefix)))) ]
