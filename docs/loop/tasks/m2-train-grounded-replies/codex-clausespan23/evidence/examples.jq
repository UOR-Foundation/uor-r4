def short: {span:[.clause[0],(.clause[-1]+1)],gate,read,status,wrong,exact};
($manifest[0]|INDEX(.id)) as $m | map(INDEX(.id)) as [$n,$c,$s] |
[$c[] | . as $b | $n[.id] as $a | $s[.id] as $w |
  {id,pair,location,owed,family,scope,job,instruction:$m[.id].repeat_instruction,
   neutral_text:$m[.id].neutral_clause,native:($a|short),correct:($b|short),neutral:($w|short),
   effect:(if $b.read!=null and $a.read==null then
     (if $b.exact and ($a.exact|not) then "recovered exact" elif $a.wrong!=$b.wrong then "moved first error" else "recovered bit only" end)
     elif $b.read==null then "unbound on true clause" elif $a.read!=null and $w.read==null then "removed by neutral" else "other" end)}] |
group_by([.location,.effect,.owed,.family,.scope,.job]) | map({n:length,example:first})
