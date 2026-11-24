def need($ok;$why): if $ok then . else error($why) end;
def cells(key): group_by(key)|map({key:(.[0]|key),rows:length});
need(length==128 and (map(.id)|unique|length)==128;"invalid IDs")
|need(group_by(.pair)|length==64 and all(.[];
  (map(.role)|sort)==["home","job"] and (map([.context,.job,.home,.foil,.conditions,.turns[0]])|unique|length)==1 and
  (map(.turns[1])|unique|length)==2);"unmatched role pairs")
|need(group_by([.conditions.fact,.conditions.declaration_family,.conditions.order,.conditions.rival])|
    length==32 and all(.[];length==4 and (map(.conditions.question_family)|unique)==[0,1] and
    (map(.context)|unique|length)==1);"questions not crossed on fixed declarations")
|need(cells([.conditions.fact,.conditions.declaration_family,.conditions.question_family,.conditions.order,.conditions.rival,.role])|
    length==128 and all(.[];.rows==1);"incomplete crossing")
|need(all(.[];(.conditions.availability=="both")==(.job!=null and .home!=null) and .foil!=null);"invalid fact availability")
|{rows:length,pairs:(map(.pair)|unique|length),contexts:(map(.context)|unique|length),
  roles:cells(.role),availability:cells(.conditions.availability),
  requested_present:cells([.role,(.[.role]!=null)]),framing:cells([.conditions.declaration_family,.conditions.question_family]),
  rival:cells([.conditions.rival,.conditions.rival_role]),fact_order:cells(.conditions.order)}
