# Rejoin actual pre-update strongest-wrong ordinals from the sealed prior fit.
def check($ok; $why): if $ok then . else error($why) end;
def dist: group_by(.)|map({key:.[0],value:length})|from_entries;
($inputs|INDEX(.case_id)) as $ix
| ($schedule|INDEX(.pair_id)) as $sched
| check(($schedule|length)==123 and ($sched|length)==123 and ($steps|length)==984;
        "unexpected sealed fit roster")
| [$steps[] as $s | $sched[$s.pair_id] as $p
   | $ix[$s.case_id] as $q | $s.side as $side
   | check(($side=="a" or $side=="b") and $q.case_id==$p[$side].case_id; "case or side mismatch")
   | (if $side=="a" then "b" else "a" end) as $partner
   | (if $s.arm=="aligned" then [$side,$partner] elif $s.arm=="exchanged" then [$partner,$side]
      else error("unknown learned arm") end) as [$t,$o]
   | $p[$t].source as $target | $p[$o].source as $other
   | check($s.target==$target and $target.prefix_index!=$other.prefix_index and
           all([$target,$other][]; . as $s | any($q.candidates[]; .absolute==$s.prefix_index and .id==$s.token_id));
           "source address/ID missing or swapped")
   | $s.rival_pick as $k | check($k==($k|floor) and $k>=1 and $k<=($q.candidates|length);"bad rival ordinal")
   | $q.candidates[$k-1] as $r
   | check($r.absolute!=$target.prefix_index and $q.prefix[$r.absolute]==$r.id; "invalid strongest wrong address")
   | {arm:$s.arm,pass:$s.pass,side:$side,pair_id:$p.pair_id,accepted:$s.accepted,
      rival:(if $r.absolute==$other.prefix_index then "other_answer"
             elif $r.touches_passage then "third_in_passage" else "third_outside_passage" end)}]
| check((group_by([.arm,.pass,.side,.pair_id])|length)==984; "duplicate step")
| group_by(.arm)|map({arm:.[0].arm,attempts:length,accepted:(map(select(.accepted))|length),
    rival:(map(.rival)|dist),
    accepted_rival:(map(select(.accepted)|.rival)|dist),
    passes:(group_by(.pass)|map({pass:.[0].pass,rival:(map(.rival)|dist)})),
    distinct_pairs_with_other_answer_as_rival:(map(select(.rival=="other_answer")|.pair_id)|unique|length)})
