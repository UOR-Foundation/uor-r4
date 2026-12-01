# Emit one immutable manifest of references and support decisions. Never pass it as client input.
def demand($predicate;$message): if $predicate then . else error($message) end;
def unique_case_ids: (map(.case_id)|unique|length)==length;
($roster[0]) as $r | $p[0] as $authored
| ($order | split("\n") | map(select(length>0)|split(" ")|{key:.[0],value:(.[1]|tonumber)})|from_entries) as $map
| ($second | INDEX(.id|tostring)) as $b
| ($third | map(. + {id:$map[.ticket]})|INDEX(.id|tostring)) as $c
| ($r|to_entries|map({key:.value.article,value:(.key+1)}|select(.value as $i|$r[$i-1].supported))|from_entries) as $pair
| demand(($r|length)==38 and ($r|unique_case_ids) and ($authored|map(.id)|sort)==[range(1;39)]
    and ($second|length)==38 and ($b|length)==38 and ($third|length)==38 and ($c|length)==38
    and ($map|length)==38;"incomplete or duplicate ballots")
| [$authored[]|. as $a|(.id|tostring) as $key|$r[.id-1] as $row
   | $pair[$row.article] as $i | $b[$key] as $reader1 | $c[$key] as $reader2
   | demand(($reader1.id==$a.id and $reader2.id==$a.id and $map[$reader2.ticket]==$a.id
        and ($a.reply|type)=="string" and ($a.reply|length)>0
        and ($reader1.supported|type)=="boolean" and ($reader2.supported|type)=="boolean");"invalid case or ballot")
   | {case_id:$row.case_id,pair:$i, article:$row.article,
      split:(if ($split[0].fit|index($i))!=null then "fit" elif ($split[0].internal|index($i))!=null then "internal" else "excluded" end),
      messages:[{role:"user",content:$row.prompt}],supported:$row.supported,reference:$a.reply,
      reference_origin:"agent_authored",ballots_agree:($reader1.supported==$row.supported and $reader2.supported==$row.supported),
      alternatives:[$reader1.response,$reader2.response]}]
