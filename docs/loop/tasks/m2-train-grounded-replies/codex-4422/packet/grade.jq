# Run with jq -n and the packet/capture inputs supplied by grade.sh.
def keyed:
  reduce .[] as $row ({}; if has($row.case_id) then error("duplicate capture key") else .[$row.case_id] = $row end);
def normalized: sub("^ *";"") | ascii_downcase;
def abstains:
  test("^(not stated|not stated in the passage|the passage does not say|i don't know|cannot be determined)\\.?$");
def stop_valid:
  ((.generated_ids|length) as $n |
    $n>0 and $n<=32 and (.generated_ids|all(.[]; type=="number" and .==floor and .>0 and .<4096)) and
    (.generated_ids[0:-1]|all(.[]; .!=1)) and
    ((.stop=="eos" and .generated_ids[-1]==1) or
     (.stop=="max_tokens" and $n==32 and .generated_ids[-1]!=1)));
def checked($tape; $labels):
  ($tape|keyed) as $rows
  | if ($rows|keys)!=($labels|keyed|keys) then error("capture roster differs from frozen label roster") else $rows end;
def request($rows;$label):
  $rows[$label.case_id].ordinary
  | if .protocol!="uor-r4.literal-role-dialogue/2" or (.text|type)!="string" or (stop_valid|not)
    then error("uncorroborated ordinary payload for "+$label.case_id) else . end;
def evaluate($arm; $fresh; $retain; $judgments):
  checked($fresh;$fresh_labels) as $f | checked($retain;$retain_labels) as $r
  | [
      $fresh_labels[] as $label | request($f;$label) as $ordinary
      | ($ordinary.text|normalized) as $answer
      | ($ordinary.stop=="eos") as $eos
      | ($label.expected==null) as $unsupported
      | (if $unsupported then ($answer|abstains) else $answer==($label.expected|normalized) end) as $text_pass
      | ($judgments|map(select(.arm==$arm and .case_id==$label.case_id))) as $matches
      | if ($matches|length)>1 or (($matches|length)==1 and ($unsupported|not)) or
           (($matches|length)==1 and $text_pass and $eos) or
           (($matches|length)==1 and (($matches[0].false_claim|type)!="boolean" or ($matches[0].reason|type)!="string" or ($matches[0].reason|length)==0)) then
          error("invalid explicit unsupported judgment")
        else . end
      | $label + {observed:$ordinary.text,normalized:$answer,stop:$ordinary.stop,
                   generated_ids:$ordinary.generated_ids,pass:($eos and $text_pass),
                   selected_span:($ordinary.p4_question_span.span // $ordinary.p4_extract_interval.span //
                      $ordinary.p4_source_writer.span // null),
                   false_claim:(if $unsupported and ($eos and $text_pass|not) then $matches[0].false_claim else false end)}
    ] as $turns
  | [
      $turns | group_by([.family,.variant])[] as $pair
      | {family:$pair[0].family,variant:$pair[0].variant,
          pass:($pair|length==2 and all(.[];.pass) and .[0].normalized!=.[1].normalized)}
    ] as $switches
  | [
      $turns | group_by([.family,.question])[] as $pair
      | {family:$pair[0].family,question:$pair[0].question,
         intended_change:($pair[0].expected != $pair[1].expected),
         pass:($pair|length==2 and all(.[];.pass) and
           ((.[0].expected==.[1].expected and .[0].expected==null) or
             ((.[0].expected!=.[1].expected)==(.[0].normalized!=.[1].normalized))))}
    ] as $edits
  | [
      $switches | group_by(.family)[] | .[0].family as $family
      | {family:$family,pass:(length==2 and all(.[];.pass) and
          ($edits|map(select(.family==$family))|length==2 and all(.[];.pass)))}
    ] as $families
  | [
      $retain_labels[] as $label | request($r;$label) as $ordinary
      | {case_id:$label.case_id,expected:$label.expected,observed:$ordinary.text,stop:$ordinary.stop,
         pass:($ordinary.stop==$label.expected_stop and $ordinary.text==$label.expected
            and $ordinary.generated_ids==$label.expected_ids)}
    ] as $retention
  | {arm:$arm,turns:$turns,question_switches:$switches,passage_edits:$edits,families:$families,
     retention:$retention,complete_replies:([$turns[]|select(.pass)]|length),
     complete_matched_pairs:([$switches[],$edits[]|select(.pass)]|length),
     complete_families:([$families[]|select(.pass)]|length),
     unsupported_abstentions:([$turns[]|select(.expected==null and .pass)]|length),
     unsupported_false_claims:([$turns[]|select(.expected==null and .false_claim==true)]|length),
     unsupported_unresolved:([$turns[]|select(.expected==null and .false_claim==null)]|map(.case_id)),
     retained:([$retention[]|select(.pass)]|length)};
if ($fresh_labels|length)!=12 or ($retain_labels|length)!=2 then error("wrong panel") else . end
| (evaluate("incumbent";$old_f;$old_r;$judgments)) as $old
| if ($new_f|length)==0 and ($new_r|length)==0 and ($swap_f|length)==0 and ($swap_r|length)==0
  then {incumbent:$old}
  else
    (evaluate("aligned";$new_f;$new_r;$judgments)) as $new
    | (evaluate("exchanged";$swap_f;$swap_r;$judgments)) as $swap
    | ([$new.turns[]|select(.expected==null and .false_claim==true)|.case_id] - 
       [$old.turns[]|select(.expected==null and .false_claim==true)|.case_id]) as $new_false
    | {incumbent:$old,aligned:$new,exchanged:$swap,newly_false_claim_cases:$new_false,
       promotion:(
           ($new.complete_replies>$old.complete_replies) and ($new.complete_replies>$swap.complete_replies)
           and ($new.complete_matched_pairs>$old.complete_matched_pairs) and ($new.complete_matched_pairs>$swap.complete_matched_pairs)
           and ($new.complete_families>$old.complete_families)
           and $new.retained==2 and ($old.unsupported_unresolved|length)==0 and ($new.unsupported_unresolved|length)==0
           and ($swap.unsupported_unresolved|length)==0 and ($new_false|length)==0)}
  end
