# input: [replay, exported_turns]
def strip: sub("\\.$";"");
.[0].arms.active.replies as $r | .[1] as $t
| [ $r[] | . as $x
    | ($r[if ($x.k % 2)==0 then $x.k+1 else $x.k-1 end]) as $m
    | ($x.accepted[0]|strip) as $a | ($m.accepted[0]|strip) as $o
    | ($t[$x.k] | map(select(.role=="user")) | .[0:-1]) as $facts
    | {k:$x.k, facts:($facts|length),
       asked_fact_told: (if ($facts[-1].content|contains($a)) then "last" else "earlier" end),
       reply: (if ($x.reply|contains($a)) then "asked fact" elif ($x.reply|contains($o)) then "other fact" else "neither" end),
       text:$x.reply} ]
