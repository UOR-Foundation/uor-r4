def demand($condition; $why):
  if $condition then . else error($why) end;

def key_fields:
  [.family_id, .fact, .order, .wrapper, .requested_role, .requested_horizon];

def physical_facts:
  [.fact_spans[] | [.role, .source_start, .source_period, .value, .body]] | sort;

demand(length == 4096 and ($order|length)==1 and ($order[0]|length)==4096; "incomplete enrollment")
| to_entries | map(.key as $i | .value + {ordinal:$i})
| demand(all(.[]; . as $r | $order[0][$r.ordinal].id == $r.id and $order[0][$r.ordinal].family == $r.family_id); "row id or family disagrees with the fitted frames")
| group_by(key_fields)
| demand(length==1024; "expected 1024 quartets")
| map(
    sort_by(.placement, (if .admission=="defer" then 0 else 1 end))
    | demand(map([.placement_name,.admission]) ==
        [["before","defer"],["before","take"],["after","defer"],["after","take"]]; "mismatched quartet labels")
    | demand((map(.placement)|unique)==[0,1] and .[0].admission_pair==.[1].admission_pair and
        .[2].admission_pair==.[3].admission_pair and .[0].admission_pair!=.[2].admission_pair; "wrong original matched pair")
    | demand((map(.family)|unique|length)==1 and (map(.id)|unique|length)==4 and
        (map(physical_facts)|unique|length)==1 and (map(.neutral)|unique|length)==1 and
        (map(.command)|unique|length)==1 and (map(.second_suffix|sort)|unique|length)==1; "invalid physical or lexical match")
    | {family:.[0].family_id, family_name:.[0].family, wrapper:.[0].wrapper, row_ids:map(.id), ordinals:map(.ordinal)}
  )
| demand((map(.family)|unique)==[0,1,2,3,4,5,6,7] and
    (map(.wrapper)|unique)==["negated","quoted"] and (group_by([.family,.wrapper])|all(.[]; length==64)) and
    ([.[].ordinals[]]|unique|length)==4096; "family, wrapper or original row coverage")
