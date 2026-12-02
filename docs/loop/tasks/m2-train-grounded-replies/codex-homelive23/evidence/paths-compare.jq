def bad($a;$b):
 first(range(0;([$a,$b]|map(length)|max)) as $j |select($a[$j]!=$b[$j])|$j) // null;
($base|INDEX(.id)) as $bs|
[$test[] as $r|$bs[$r.id] as $b| {id:$r.id,gained:(($r.passes|length)>($b.passes|length)),avoided:(($r.passes|length)<($b.passes|length)),
 passes:[range(0;([$b.passes,$r.passes]|map(length)|min)) as $i |
 $b.passes[$i] as $old|$r.passes[$i] as $new|
 {decision:($old.reader==$new.reader and $old.release==$new.release),
 first_step_change:bad($old.steps;$new.steps),terminal:($old.terminal==$new.terminal)}]}]|
{rows:length,avoided:map(select(.avoided))|length,added:map(select(.gained))|length,
 matched_attempts:map(.passes|length)|add,changed_release_or_reader:[.[]|select(any(.passes[];.decision|not))|.id],
 changed_steps:([.[].passes[]|select(.first_step_change!=null)]|length),
 changed_terminations:([.[].passes[]|select(.terminal|not)]|length)}
