# Match the ordinal/length recovered from the CUDA tape to every ordinary copy event.
([$device[] | {key:(.id|tostring),value:.}] | from_entries) as $d |
if ($device|length)!=64 or ($d|length)!=64 or ($ordinary|length)!=64 or ($ordinary|map(.id)|unique|length)!=64 then error("invalid roster") else . end |
[$ordinary[] | . as $row | $d[(.id|tostring)] as $s | .trace.learned_source as $r |
    [$r.events[] | select(.action=="enter" or .action=="continue")] as $copied |
    if $s.id!=$row.id then error("unknown physical id")
    elif $s.start==null then
      if $s.end!=null or ($copied|length)!=0 then error("abstention disagrees") else 0 end
    else
      if $s.end<=$s.start or $r.source_range==null or
        ($copied|map(.address)) != [range($s.start;$s.end)|.+$r.source_range[0]] or
        ($copied|map(.cursor)) != [range($s.start+1;$s.end+1)] or
        ($r.events[($copied|length)] | (.action!="release" and .action!="release_eos") or .cursor!=$s.end)
      then error("source interval or release differs from physical tape") else ($copied|length) end
    end] as $counts |
{rows:($counts|length),selected:($counts|map(select(.>0))|length),copied_steps:($counts|add)}
