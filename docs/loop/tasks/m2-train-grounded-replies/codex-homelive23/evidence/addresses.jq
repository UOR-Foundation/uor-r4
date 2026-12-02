def hist(f):group_by(f)|map({k:(.[0]|f),n:length});
map(INDEX(.id)) as [$native,$auth,$foil] |
[$auth[] as $r | $native[$r.id].passes[-1] as $b |$r.passes[-1] as $a|$foil[$r.id].passes[-1] as $w |
 {id:$r.id,order:$r.order,owed:$r.owed,terminal:$r.stop,b:$b,a:$a,w:$w,home:$r.home,e:$a.read,f:$w.read}] as $rows |
{statuses:($rows|hist([.terminal,.e.boundary,.e.status,.f.status])),
 addressed:($rows|map(select(.e.applied))|{n:length,correct_assistant:map(select(.e.expected_source==.a.read.final.source and .e.expected_token==2097))|length,
 positive_rival:map(select(.f.status=="wrong_address" and .f.proposed_source!=.e.expected_source and .f.proposed_token==2097))|length}),
 outcomes:($rows|hist([.terminal,.order,.b.physical,.a.physical])),
 first_error_by_source:($rows|map(select(.terminal=="home" and .a.physical_wrong!=null))|hist([.a.physical_wrong[1],.a.physical_wrong[2],(.a.physical_wrong[0]-.a.gate),
 (if .a.physical_wrong[3]==null then "no_source_required" elif .a.physical_wrong[4]==null then "missing_source"
 elif .a.physical_wrong[3]==.a.physical_wrong[4] then "right_source" else "other_source" end)])),
 sources:($rows|map(select(.a.opened and .e.applied))|hist([.e.expected_source,.f.proposed_source,.home,.a.entered])),
 sample:([first($rows[]|select(.b.opened and .b.wrong!=null and .b.wrong[1:]==[2097,null] and .e.applied)),
  first($rows[]|select(.e.applied and .a.entered)),first($rows[]|select(.b.physical and (.a.physical|not))),
  first($rows[]|select(.a.wrong!=null and .a.wrong[1:]==[1,617] and .a.physical_wrong[3]!=null and .a.physical_wrong[4]==null))]|map(select(.!=null))|unique_by(.id))}
