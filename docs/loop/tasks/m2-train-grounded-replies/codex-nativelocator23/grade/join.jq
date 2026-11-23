def need($ok;$why): if $ok then . else error($why) end;
def address: [.start,.end];
def names: ["positional","content","command","other"];
def candidate($locator;$address): [$locator.candidates[]|select(.span==$address)]|first // null;
def matched_reader($arm;$candidate):
  $candidate!=null and $candidate.bit==$arm.selected and $candidate.status==$arm.evidence.reader.status;
def check_locator($row;$arms;$i):
  $arms.content[$i] as $content |
  $arms.command[$i] as $primary | $arms.other[$i] as $other |
  $content.evidence.reader.locator as $loc |
  ($loc.candidates|map(.span)) as $seen |
  ($row.eligible|map(address)) as $eligible |
  ([$loc.candidates[]|select(.admission=="admitted")]) as $admitted |
  ([$admitted[].bit]|unique|length==2) as $conflict |
  candidate($loc;($row.address.command|address)) as $primary_candidate |
  candidate($loc;($row.address.other|address)) as $other_candidate |
  need($loc!=null and ($loc.candidates|type)=="array" and $seen==($seen|unique)
    and all($seen[];. as $span|$eligible|index($span)!=null)
    and all($loc.candidates[];
      (.status|type)=="string" and
      (if .admission=="admitted" then (.bit|type)=="boolean"
       else .bit==null and (.admission=="unresolved_command" or .admission=="no_command" or .admission=="address_unavailable")
       end));
    "content reported a malformed or physically invalid candidate on "+$row.id) |
  need($loc.conflict==$conflict
    and (if $conflict then $loc.status=="conflicting_actions" and $loc.selected_span==null
      elif ($admitted|length)==1 then $loc.status=="unique_action" and $loc.selected_span==$admitted[0].span
      elif ($admitted|length)>1 then $loc.status=="multiple_agreeing_actions" and $loc.selected_span==null
      else ($loc.status=="unresolved_command" or $loc.status=="no_action" or $loc.status=="clause_unavailable")
        and $loc.selected_span==null end)
    and ($loc.selected_span==null or $content.selected==$admitted[0].bit);
    "content's choice disagrees with its recorded candidate admission on "+$row.id) |
  need(($primary==null or $primary_candidate==null or matched_reader($primary;$primary_candidate))
    and ($other==null or $other_candidate==null or matched_reader($other;$other_candidate));
    "same-span candidate disagrees with the addressed reader on "+$row.id) |
  (if $loc.selected_span==($row.address.command|address) then "command"
   elif $loc.selected_span==($row.address.other|address) then "other" else null end) as $selected_arm |
  need($selected_arm==null or $arms[$selected_arm][$i]==null or
    ($content|.evidence.reader|del(.locator))==$arms[$selected_arm][$i].evidence.reader;
    "same-span inference or consumption changed on "+$row.id) |
  {candidate_count:($loc.candidates|length),all_eligible_seen:($seen==$eligible),
   extra_admitted:([$admitted[]|select(.span!=($row.address.command|address) and .span!=($row.address.other|address))]|length),
   command:$primary_candidate,other:$other_candidate,status:$loc.status,conflict:$loc.conflict,
   selected_arm:$selected_arm,
   same_selected_trajectory:(if $selected_arm==null or $arms[$selected_arm][$i]==null then null
    else ($content|[.reply,.sourced_periods,.terminal,.first_after_gate,.pending_status,.retry,.discarded])
      == ($arms[$selected_arm][$i]|[.reply,.sourced_periods,.terminal,.first_after_gate,.pending_status,.retry,.discarded]) end)};
($packet[0].cases | INDEX(.id)) as $rows |
map(INDEX(.id)) as $raw |
(names) as $names |
need(($raw|length)==($names|length) and all($raw[];keys==($rows|keys));"incomplete arm census") |
[$rows[] as $row |
 $row.id as $id |
 ([range(0;($names|length))|{key:$names[.],value:$raw[.][$id].arms}]|from_entries) as $arms |
 need(([$raw[]|.[$id].route]|unique|length)==1;"form route changed on "+$id) |
 need(all(range(0;([$arms[]|length]|max));. as $i|
   ([$arms[]|.[$i]|select(.!=null)|.prefix]|unique|length)==1);
   "shared attempt changed opening, legacy inference, terminal policy or physical gate on "+$id) |
 (if $row.position=="early" then "other" else "command" end) as $aligned |
 need($arms.positional==$arms[$aligned];"forcing the same span changed graded data on "+$id) |
 ([range(0;($arms.content|length)) as $i|check_locator($row;$arms;$i)]) as $locator |
 ($row|{id,pair_id,condition,position,first_action,second_action,family,form,scope,referent,
   order,owed,terminal_action,ordinary_eos,ordinary_exact}) +
 {locator:$locator,arms:($arms|map_values(map(del(.prefix))))}]
