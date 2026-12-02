def need($ok;$why): if $ok then . else error($why) end;
def cells(key): group_by(key) | map({key:(.[0]|key),rows:length});
def ok:
 .conditions as $c | .home as $h | .foil as $f |
 .id==$c.id and .terminal_action==$c.terminal_action and .turns==
 ["My current job is "+.job_value+".",([.opener,$h.text,$f.text,.command,.neutral,.terminal_text,.question]|join(" "))] and
 $c.positive and ($c.held|not) and $c.mention_order=="home_first" and
 [$c.home_position,$c.foil_position]==[1,2] and
 [$h.kind,$h.value,$h.text,$h.punctuation]==["assertion",.home_value,($h.head+" "+.home_value+"."),"."] and
 {canonical:"I currently live in",now:"I now live in",bare:"I live in"}[$c.assertion]==$h.head and
 $f.value==.foil_value and $f.text==($f.head+" "+.foil_value+$f.punctuation) and
 [$f.head,$f.punctuation]=={question:["I currently live in","?"],negation:["I do not live in","."]}[$c.competitor] and
 $c.competitor==$f.kind and ([.job_value,.home_value,.foil_value]|unique|length)==3 and
 .owed==($c.effective_decision==true);
need(length==128 and (map(.id)|unique|length)==128 and all(.[];ok);"manifest or label mismatch")
| need((map(.conditions.fact_id)|unique)==[0,1,2,3] and (map(.conditions.question_id)|unique)==[0,1,2,3]
       and (map(.conditions.assertion)|unique)==["canonical"] and (map(.conditions.competitor)|unique)==["negation","question"]
       and (map(.owed)|unique)==[false,true] and (map(.terminal_action)|unique)==["home","stop"];"factor levels")
| need(cells([.conditions.fact_id,.conditions.question_id,.conditions.competitor,.owed,.terminal_action])|
       length==128 and all(.[];.rows==1);"factor crossing")
| need((map([.job_value,.home_value,.foil_value])|unique|length)==4 and
       (group_by(.conditions.fact_id)|all(.[];(map([.job_value,.home_value,.foil_value])|unique|length)==1))
       and ([.[]|.job_value,.home_value,.foil_value]|unique|length)==12 and
       (map(.question)|unique|length)==4 and (group_by(.conditions.question_id)|all(.[];(map(.question)|unique|length)==1)) and
       (map([.opener,.neutral,.home.head,.role_order])|unique|length)==1 and
       (group_by(.owed)|all(.[];(map([.command,.conditions.command_variant])|unique|length)==1));"nuisance wording or factor labels changed")
| need(group_by(.conditions.terminal_pair)|length==64 and all(.[];length==2 and
       (map(.terminal_action)|sort)==["home","stop"] and
       (map(del(.id,.turns[1],.conditions.id,.conditions.terminal_action,.terminal_action,.terminal_text))|unique|length)==1);
       "terminal pairs change another factor")
| {all_rows:length,positives:length,negatives:0,terminal_pairs:(map(.conditions.terminal_pair)|unique|length),
   fact_blocks:(map(.conditions.fact_id)|unique|length),questions:cells([.conditions.question_id,.question]),
   crosses:cells([.conditions.fact_id,.conditions.question_id]),strata:cells([.conditions.competitor,.owed,.terminal_action])}
