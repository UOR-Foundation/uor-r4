# Independently enumerate eligible stands for each observed failed pointer on the
# historical exact-stop witnesses. All these events use the native pair mode.
($grades[0].rows|INDEX(.id)) as $g |
[.[] as $p | $g[$p.id] as $r | $p.nothing.passes[0] as $f |
 select($r.intent=="stop" and $f.discarded and $f.reply==$r.gold) |
 {id:$r.id,wording:$r.wording,job:$r.job,home:$r.home,
  first_pass:$f.reply,retained:$p.nothing.reply,retained_first:$r.correct.first,
  events:[$f.miss_events[] as $e | $e.dependency as $d |
    if $d.kind!="pointer_stand" or $d.stand_by!="pair" or $d.wide or $d.reach<1 or $d.before==null then error("unexpected dependency") else . end |
    ($p.prompt + $f.reply[:$e.index]) as $ctx |
    [range($d.floor;$d.anchor) as $i|select($i+$d.reach<$d.anchor and $ctx[$i]==$d.anchor_token) | $i] as $stands |
    [$stands[] as $i|select($ctx[$i+$d.reach-1]==$d.before)|$i] as $eligible |
    if ($eligible|length)!=0 or $ctx[$d.anchor]!=$d.anchor_token then error("reported pointer miss has an eligible source or unbound anchor") else . end |
    {index:$e.index,form:$e.form,tier:$e.tier,rank:$e.rank,slot:$e.slot,support:$e.right,entry:$e.entry,
     anchor:$d.anchor,anchor_id:$d.anchor_token,before:$d.before,earlier_anchor_count:($stands|length),eligible_stands:($eligible|length),
     winner_form:$e.decision.raw[2],winner_id:$e.decision.raw[22],source:$e.decision.raw[21],action:$e.decision.action}]}] |
if length!=32 or any(.[];.events|length!=7) then error("historical witness count differs") else . end
