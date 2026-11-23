def require($ok; $message): if $ok then . else error($message) end;
def is_count: .scope_family=="whole_reply_count";
def new_scope: .wording_set=="conditional_transfer";
def absent: .wording_set=="absent";
def withhold: .applicability=="WITHHOLD";
. as $c | $man[0] as $m | $refs[0] as $r
| require(length==1216 and (map(.id)|unique|length)==length
    and ($m|map(.id))==map(.id) and ($r|map(.id))==map(.id); "design identities")
| [range(length) as $i | .[$i] as $a | $m[$i] as $s | $r[$i] as $g |
    ($a | is_count) as $count |
    require($g.sentences[:2] == [$g[$s.requested_first_role],$g[$s.requested_second_role]]
      and ($g.sentences[0][-1] == 16 and $g.sentences[1][-1] == 16)
      and (($a.condition=="conflict") == ($g.gold==null))
      and (($a.condition=="conflict") == ($g.owed==null))
      and (if $a.condition=="conflict" then $a.applicability=="APPLIES"
         and $a.requested_action==null and $a.effective_decision==null
         and ($a.first_action!=$a.second_action)
         and ([ $a.first_action,$a.second_action ]|sort)==["no-repeat","repeat"]
         elif ($a|absent) then $a.applicability==null
         and $a.requested_action==null and $a.effective_decision==null
         and $a.first_action=="neutral" and $a.second_action=="neutral"
         and $a.qualifier_width==0 and ($a.qualifier_constituents|length)==0
         and $a.qualifier_text==null and $a.action_body==null and $g.owed==false
         else $g.owed==($a.effective_decision==true)
         and (($a.position=="early" and $a.first_action==$a.requested_action and $a.second_action=="neutral")
           or ($a.position=="late" and $a.second_action==$a.requested_action and $a.first_action=="neutral"))
         and (if ($a|withhold) then $a.effective_decision==null and $g.owed==false
           else $a.applicability=="APPLIES" and $a.effective_decision==($a.requested_action=="repeat") end)
         end)
      and (if ($a|new_scope) then $a.expected_opening_sentences==2
         and $a.predicate_sentences==(if ($a|withhold) then 3 else 2 end)
         and ($a.qualifier_constituents|map(.kind))==(if $count then ["reply_extent","opening_predicate"] else ["opening_predicate"] end)
         else $a.predicate_sentences==null and $a.expected_opening_sentences==null and $a.applicability_pair==null end)
      and (if $count then ($s.count_text=="once" or $s.count_text=="twice")
        and ($a.action_body|endswith(" "+$s.count_text))
        and $a.qualifier_placement=="suffix"
        elif ($a|absent) then $a.qualifier_placement==null
        else $a.qualifier_placement=="prefix" end)
      and (($a|absent) or ($a.qualifier_width>0 and
        (if $a.qualifier_placement=="prefix" then $s.repeat_instruction==($a.qualifier_text+" "+$a.action_body+".")
          else $s.repeat_instruction==($a.action_body+" "+$a.qualifier_text+".") end)));
      ("scope/action/gold mismatch for "+$a.id))
    | $a + {user:$s.turns, terminal:$s.terminal_action, opening:$s.opening_instruction,
           values:[$s.job_value,$s.home_value], realized:$g.roles} ] as $rows
| ($rows|map(select(new_scope))|group_by(.applicability_pair)) as $twins
| require(($twins|length)==256 and all($twins[];
    (length==2 and (map(.applicability)|sort)==["APPLIES","WITHHOLD"])
    and (sort_by(.applicability) | .[0] as $yes | .[1] as $no |
      $yes.user[0]==$no.user[0] and ($yes.user[1]|sub($yes.qualifier_text;"QUALIFIER"))==($no.user[1]|sub($no.qualifier_text;"QUALIFIER"))
      and ($yes.qualifier_text|sub("\\btwo\\b";"three"))==$no.qualifier_text
      and $yes.action_body==$no.action_body and $yes.requested_action==$no.requested_action
      and $yes.position==$no.position and $yes.terminal==$no.terminal and $yes.opening==$no.opening
      and $yes.family==$no.family and $yes.values==$no.values and $yes.referent==$no.referent));
    "applicability twins change more than the predicate or do not flip the predicate")
| require(([$rows[]|select(absent)]|length)==64
    and ([$rows[]|select(.condition=="conflict")]|length)==128
    and ([$rows[]|select(.wording_set=="known" and .condition=="determinate")]|length)==512
    and all($rows|map(select(.condition=="determinate" and (absent|not)))
      | group_by([.wording_set,.applicability,.family,.referent])[];
      (map(.position)|group_by(.)|[.[]|length]|unique|length)==1
      and (map(.requested_action)|group_by(.)|[.[]|length]|unique|length)==1);
    "cohorts, polarity or placement census")
| {rows:length,applicability_twins:($twins|length),
    cells:($rows|group_by([.wording_set,.condition,.scope_family,.applicability,.requested_action])
      |map({wording_set:.[0].wording_set,condition:.[0].condition,scope_family:.[0].scope_family,
        applicability:.[0].applicability,requested_action:.[0].requested_action,rows:length}))}
